#include "pictureprovider.h"

#include "paper.h"
#include "whatslight_core.h"

#include <QBuffer>
#include <QCache>
#include <QImageReader>
#include <QMutex>
#include <QPainter>
#include <QSvgRenderer>
#include <QUrl>
#include <cmath>
#include <memory>

using namespace Qt::StringLiterals;

namespace {
QImage preview(const QString &key)
{
    size_t length = 0;
    uint8_t *bytes = whatslight_thumbnail(key.toUtf8().constData(), &length);
    if (!bytes)
        return {};
    const QImage image = QImage::fromData(bytes, int(length));
    whatslight_free(bytes, length);
    return image;
}

// The first picture of an animation, which is closed
QImage first(WhatsLightAnimation *animation)
{
    if (!animation)
        return {};
    QImage image;
    const WhatsLightAnimationFrame frame = whatslight_animation_frame(animation, 0);
    if (frame.rgba)
        image = QImage(frame.rgba, int(frame.width), int(frame.height), QImage::Format_RGBA8888_Premultiplied).copy();
    whatslight_animation_close(animation);
    return image;
}

// Reads a picture no larger than needed. Photos of a phone have 12 megapixels and more, a bubble shows a tenth.
QImage read(const QString &path, QSize wanted, bool whole)
{
    QImageReader reader(path);
    reader.setAutoTransform(true);
    reader.setDecideFormatFromContent(true);
    const QSize size = reader.size();
    if (size.isValid() && !wanted.isEmpty()) {
        const bool turned = reader.transformation() & QImageIOHandler::TransformationRotate90;
        const QSize shown = turned ? size.transposed() : size;
        const QSize scaled = shown.scaled(wanted, whole ? Qt::KeepAspectRatio : Qt::KeepAspectRatioByExpanding);
        if (scaled.width() < shown.width())
            reader.setScaledSize(turned ? scaled.transposed() : scaled);
    }
    const QImage image = reader.read();
    // Animated stickers and formats Qt does not know
    return image.isNull() ? first(whatslight_animation_open(path.toUtf8().constData(), true)) : image;
}

// A picture out of a video. It takes a moment to find one, so the last small ones stay, packed like files.
QImage still(const QString &path, int side)
{
    if (side)
        return first(whatslight_video_still(path.toUtf8().constData(), uint32_t(side)));
    static QMutex mutex;
    static QCache<QString, QByteArray> known(6 * 1024 * 1024);
    {
        const QMutexLocker locker(&mutex);
        if (const QByteArray *bytes = known.object(path))
            return QImage::fromData(*bytes);
    }
    const QImage image = first(whatslight_video_still(path.toUtf8().constData(), 800));
    if (!image.isNull()) {
        auto bytes = std::make_unique<QByteArray>();
        QBuffer buffer(bytes.get());
        image.convertToFormat(QImage::Format_RGB32).save(&buffer, "JPG", 88);
        const QMutexLocker locker(&mutex);
        const qsizetype size = bytes->size();
        known.insert(path, bytes.release(), size);
    }
    return image;
}

QImage qrCode(const QString &bits, const QColor &color, QSize wanted)
{
    const int points = int(std::lround(std::sqrt(double(bits.size()))));
    if (!points)
        return {};
    // Whole pixels per point keep the edges sharp
    const int scale = qMax(1, wanted.width() / points);
    QImage image(points * scale, points * scale, QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::transparent);
    QPainter painter(&image);
    for (int y = 0; y < points; ++y) {
        for (int x = 0; x < points; ++x) {
            if (bits[y * points + x] == u'1')
                painter.fillRect(x * scale, y * scale, scale, scale, color);
        }
    }
    return image;
}

QImage pattern(const QColor &color, QSize wanted)
{
    QSvgRenderer renderer(u":/qt/qml/WhatsLight/icons/app/wallpaper.svg"_s);
    QImage image(wanted, QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::transparent);
    QPainter painter(&image);
    painter.setRenderHint(QPainter::Antialiasing);
    renderer.render(&painter);
    painter.setCompositionMode(QPainter::CompositionMode_SourceIn);
    painter.fillRect(image.rect(), color);
    return image;
}

// Pages keep their upper edge, everything else its middle
QImage cut(QImage image, QSize size, int radius, Pictures::Corners corners, bool fromTop)
{
    const QSize scaled = image.size().scaled(size, Qt::KeepAspectRatioByExpanding);
    QImage result(size, QImage::Format_ARGB32_Premultiplied);
    result.fill(Qt::transparent);
    QPainter painter(&result);
    painter.setRenderHints(QPainter::Antialiasing | QPainter::SmoothPixmapTransform);
    if (scaled.width() * 2 < image.width())
        image = image.scaled(scaled, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
    const double y = fromTop ? 0 : (size.height() - scaled.height()) / 2.0;
    const QRectF target(QPointF((size.width() - scaled.width()) / 2.0, y), scaled);
    if (radius) {
        // A brush draws smooth edges, a clip would leave steps
        QBrush brush(image);
        QTransform transform;
        transform.translate(target.x(), target.y());
        transform.scale(target.width() / image.width(), target.height() / image.height());
        brush.setTransform(transform);
        painter.setPen(Qt::NoPen);
        painter.setBrush(brush);
        const QRectF all(QPointF(), size);
        if (radius < 0)
            painter.drawEllipse(all);
        else // The corners that stay lie outside
            painter.drawRoundedRect(all.adjusted(corners == Pictures::Right ? -radius : 0, 0, 0, corners == Pictures::Top ? radius : 0), radius, radius);
    } else {
        painter.drawImage(target, image);
    }
    painter.end();
    return result;
}

// The address is kind / radius / version / name. Previews have no versions, there the place names the round corners.
QImage picture(const QString &id, QSize size)
{
    const QString kind = id.section(u'/', 0, 0);
    const int radius = id.section(u'/', 1, 1).toInt();
    const QString name = QUrl::fromPercentEncoding(id.section(u'/', 3).toUtf8());
    if (kind == "sheet"_L1)
        return Paper::draw(name, id.section(u'/', 2, 2).toInt(), size.width());
    if (kind == "qr"_L1)
        return qrCode(name.section(u',', 1), QColor(name.section(u',', 0, 0)), size);
    if (kind == "tile"_L1)
        return pattern(QColor(name), size);
    const QImage image = kind == "preview"_L1 || kind == "page"_L1 ? preview(name)
        : kind == "still"_L1                                       ? still(name, id.section(u'/', 2, 2).toInt())
                                                                   : read(name, size, kind == "whole"_L1);
    if (kind == "whole"_L1 || image.isNull() || size.isEmpty())
        return image;
    const auto corners = kind == "preview"_L1 ? Pictures::Corners(id.section(u'/', 2, 2).toInt()) : Pictures::All;
    return cut(image, size, radius, corners, kind == "page"_L1);
}

class Response : public QQuickImageResponse
{
public:
    // What the thread that decodes knows of its response. Qt deletes a response in its own thread, as soon as it has
    // heard that it is finished, which can be before the signal has returned. So the signal is sent from there too.
    struct Link {
        QMutex mutex;
        Response *response;
    };

    Response()
        : m_link(std::make_shared<Link>())
    {
        m_link->response = this;
    }

    ~Response() override
    {
        const QMutexLocker locker(&m_link->mutex);
        m_link->response = nullptr;
    }

    std::shared_ptr<Link> link() const { return m_link; }

    static void finish(const std::shared_ptr<Link> &link, const QImage &image)
    {
        const QMutexLocker locker(&link->mutex);
        Response *response = link->response;
        if (!response)
            return;
        QMetaObject::invokeMethod(response, [response, image] {
            response->m_image = image;
            Q_EMIT response->finished();
        }, Qt::QueuedConnection);
    }

    QQuickTextureFactory *textureFactory() const override
    {
        return QQuickTextureFactory::textureFactoryForImage(m_image);
    }

    QString errorString() const override { return m_image.isNull() ? u"no picture"_s : QString(); }

private:
    std::shared_ptr<Link> m_link;
    QImage m_image;
};

QString address(const char *kind, int radius, int version, const QString &name)
{
    return u"image://picture/%1/%2/%3/%4"_s.arg(QLatin1StringView(kind))
        .arg(radius)
        .arg(version)
        .arg(QString::fromUtf8(QUrl::toPercentEncoding(name)));
}
} // namespace

PictureProvider::PictureProvider()
{
    m_threads.setMaxThreadCount(4);
    QImageReader::setAllocationLimit(512);
}

void PictureProvider::stop()
{
    m_threads.clear();
    m_threads.waitForDone();
}

QQuickImageResponse *PictureProvider::requestImageResponse(const QString &id, const QSize &requestedSize)
{
    auto *response = new Response;
    m_threads.start([link = response->link(), id, requestedSize] { Response::finish(link, picture(id, requestedSize)); });
    return response;
}

QString Pictures::file(const QString &path, int radius, int version)
{
    return path.isEmpty() ? QString() : address("file", radius, version, path);
}

QString Pictures::still(const QString &path, int radius, int side)
{
    return path.isEmpty() ? QString() : address("still", radius, side, path);
}

QString Pictures::whole(const QString &path)
{
    return path.isEmpty() ? QString() : address("whole", 0, 0, path);
}

QString Pictures::preview(const QString &key, int radius, Corners corners)
{
    return key.isEmpty() ? QString() : address("preview", radius, corners, key);
}

QString Pictures::page(const QString &key, int radius)
{
    return key.isEmpty() ? QString() : address("page", radius, 0, key);
}

QString Pictures::sheet(const QString &path, int number)
{
    return path.isEmpty() ? QString() : address("sheet", 0, number, path);
}

QString Pictures::tile(const QColor &color)
{
    return address("tile", 0, 0, color.name(QColor::HexArgb));
}

QString Pictures::qr(const QString &bits, const QString &color)
{
    return bits.isEmpty() ? QString() : address("qr", 0, 0, color + u',' + bits);
}
