#include "animatedpicture.h"

#include "whatslight_core.h"

#include <QHash>
#include <QPointer>
#include <QQuickWindow>
#include <QSGImageNode>
#include <QThreadPool>

namespace {
QHash<QString, std::weak_ptr<const Frames>> cache; // main thread only

QThreadPool *threads()
{
    static QThreadPool pool;
    pool.setMaxThreadCount(2);
    return &pool;
}

std::shared_ptr<Frames> decode(const QString &path)
{
    auto result = std::make_shared<Frames>();
    WhatsLightAnimation *animation = whatslight_animation_open(path.toUtf8().constData(), false);
    for (size_t i = 0; i < whatslight_animation_length(animation); ++i) {
        const WhatsLightAnimationFrame frame = whatslight_animation_frame(animation, i);
        const QImage image(frame.rgba, int(frame.width), int(frame.height), QImage::Format_RGBA8888_Premultiplied);
        result->frames.append({image.copy(), int(frame.milliseconds)});
    }
    whatslight_animation_close(animation);
    return result;
}
} // namespace

AnimatedPicture::AnimatedPicture(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents);
    m_timer.setSingleShot(true);
    m_timer.setTimerType(Qt::PreciseTimer);
    connect(&m_timer, &QTimer::timeout, this, [this] {
        if (!ready())
            return;
        m_current = (m_current + 1) % int(m_frames->frames.size());
        m_changed = true;
        update();
        schedule();
    });
}

void AnimatedPicture::setPath(const QString &path)
{
    if (m_path == path)
        return;
    m_path = path;
    m_frames.reset();
    m_current = 0;
    m_changed = true;
    Q_EMIT pathChanged();
    Q_EMIT readyChanged();
    load();
}

void AnimatedPicture::setPlaying(bool playing)
{
    if (m_playing == playing)
        return;
    m_playing = playing;
    schedule();
    Q_EMIT playingChanged();
}

void AnimatedPicture::componentComplete()
{
    QQuickItem::componentComplete();
    load();
}

void AnimatedPicture::itemChange(ItemChange change, const ItemChangeData &data)
{
    QQuickItem::itemChange(change, data);
    if (change != ItemVisibleHasChanged)
        return;
    if (data.boolValue) {
        load();
    } else {
        m_timer.stop();
        m_frames.reset();
    }
}

void AnimatedPicture::load()
{
    if (!isComponentComplete() || !isVisible() || m_path.isEmpty() || m_frames) {
        update();
        return;
    }
    if (auto known = cache.value(m_path).lock()) {
        m_frames = known;
        m_changed = true;
        update();
        schedule();
        Q_EMIT readyChanged();
        return;
    }
    threads()->start([path = m_path, self = QPointer(this)] {
        std::shared_ptr<const Frames> frames = decode(path);
        QMetaObject::invokeMethod(
            qApp,
            [path, self, frames] {
                if (!self || self->m_path != path || !self->isVisible())
                    return;
                cache.insert(path, frames);
                self->m_frames = frames;
                self->m_changed = true;
                self->update();
                self->schedule();
                Q_EMIT self->readyChanged();
            },
            Qt::QueuedConnection);
    });
}

void AnimatedPicture::schedule()
{
    if (m_playing && ready() && m_frames->frames.size() > 1 && isVisible())
        m_timer.start(qMax(20, m_frames->frames[m_current].milliseconds));
    else
        m_timer.stop();
}

QSGNode *AnimatedPicture::updatePaintNode(QSGNode *old, UpdatePaintNodeData *)
{
    auto *node = static_cast<QSGImageNode *>(old);
    if (!ready()) {
        delete node;
        return nullptr;
    }
    if (!node) {
        node = window()->createImageNode();
        node->setOwnsTexture(true);
        node->setFiltering(QSGTexture::Linear);
        m_changed = true;
    }
    const QImage &image = m_frames->frames[m_current].image;
    if (std::exchange(m_changed, false))
        node->setTexture(window()->createTextureFromImage(image, QQuickWindow::TextureHasAlphaChannel));
    const QSizeF size = QSizeF(image.size()).scaled(boundingRect().size(), Qt::KeepAspectRatio);
    node->setRect(QRectF(QPointF((width() - size.width()) / 2, (height() - size.height()) / 2), size));
    return node;
}
