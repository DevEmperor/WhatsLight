#include "callvideo.h"

#include "core.h"

#include <QQuickWindow>
#include <QSGImageNode>

CallVideo::CallVideo(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents);
    connect(this, &CallVideo::slotChanged, this, &CallVideo::refresh);
    if (Core *core = Core::instance()) {
        connect(core, &Core::callPictureChanged, this, [this](const QString &slot) {
            if (slot == m_slot)
                refresh();
        });
    }
}

void CallVideo::refresh()
{
    m_changed = true;
    const bool active = Core::instance() && !Core::instance()->callPicture(m_slot).isNull();
    if (m_active != active) {
        m_active = active;
        Q_EMIT activeChanged();
    }
    update();
}

QSGNode *CallVideo::updatePaintNode(QSGNode *old, UpdatePaintNodeData *)
{
    auto *node = static_cast<QSGImageNode *>(old);
    const QImage image = Core::instance() ? Core::instance()->callPicture(m_slot) : QImage();
    if (image.isNull() || width() <= 0 || height() <= 0) {
        delete node;
        return nullptr;
    }
    if (!node) {
        node = window()->createImageNode();
        node->setOwnsTexture(true);
        node->setFiltering(QSGTexture::Linear);
        m_changed = true;
    }
    if (std::exchange(m_changed, false))
        node->setTexture(window()->createTextureFromImage(image, QQuickWindow::TextureIsOpaque));
    node->setTextureCoordinatesTransform(m_mirrored ? QSGImageNode::MirrorHorizontally : QSGImageNode::NoTransform);
    const QSizeF picture = image.size();
    if (m_fill) {
        const QSizeF part = size().scaled(picture, Qt::KeepAspectRatio);
        node->setSourceRect(QRectF(QPointF((picture.width() - part.width()) / 2, (picture.height() - part.height()) / 2), part));
        node->setRect(boundingRect());
    } else {
        const QSizeF part = picture.scaled(size(), Qt::KeepAspectRatio);
        node->setSourceRect(QRectF(QPointF(), picture));
        node->setRect(QRectF(QPointF((width() - part.width()) / 2, (height() - part.height()) / 2), part));
    }
    return node;
}
