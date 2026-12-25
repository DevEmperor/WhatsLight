#include "pictureprovider.h"

#include "whatslight_core.h"

#include <QImageReader>
#include <QPainter>
#include <QSvgRenderer>
#include <QUrl>
#include <cmath>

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
    QImage image = reader.read();
    if (!image.isNull())
        return image;
    // Animated stickers and formats Qt does not know
    if (WhatsLightAnimation *animation = whatslight_animation_open(path.toUtf8().constData(), true)) {
        const WhatsLightAnimationFrame frame = whatslight_animation_frame(animation, 0);
        if (frame.rgba) {
            image = QImage(frame.rgba, int(frame.width), int(frame.height), QImage::Format_RGBA8888_Premultiplied)
                        .copy();
        }
        whatslight_animation_close(animation);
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

class Response : public QQuickImageResponse, public QRunnable
{
public:
    Response(const QString &id, const QSize &size)
        : m_id(id)
        , m_size(size)
    {
        setAutoDelete(false);
    }

    QQuickTextureFactory *textureFactory() const override
    {
        return QQuickTextureFactory::textureFactoryForImage(m_image);
    }

    QString errorString() const override { return m_image.isNull() ? u"no picture"_s : QString(); }

    void run() override
    {
        // kind / radius / version / name
        const QString kind = m_id.section(u'/', 0, 0);
        const int radius = m_id.section(u'/', 1, 1).toInt();
        const QString name = QUrl::fromPercentEncoding(m_id.section(u'/', 3).toUtf8());
        if (kind == "qr"_L1) {
            m_image = qrCode(name.section(u',', 1), QColor(name.section(u',', 0, 0)), m_size);
        } else if (kind == "tile"_L1) {
            m_image = pattern(QColor(name), m_size);
        } else {
            m_image = kind == "preview"_L1 || kind == "page"_L1 ? preview(name) : read(name, m_size, kind == "whole"_L1);
            if (kind != "whole"_L1 && !m_image.isNull() && !m_size.isEmpty())
                cut(radius, kind == "page"_L1);
        }
        Q_EMIT finished();
    }

private:
    // Pages keep their upper edge, everything else its middle
    void cut(int radius, bool fromTop)
    {
        const QSize scaled = m_image.size().scaled(m_size, Qt::KeepAspectRatioByExpanding);
        QImage result(m_size, QImage::Format_ARGB32_Premultiplied);
        result.fill(Qt::transparent);
        QPainter painter(&result);
        painter.setRenderHints(QPainter::Antialiasing | QPainter::SmoothPixmapTransform);
        if (scaled.width() * 2 < m_image.width())
            m_image = m_image.scaled(scaled, Qt::IgnoreAspectRatio, Qt::SmoothTransformation);
        const double y = fromTop ? 0 : (m_size.height() - scaled.height()) / 2.0;
        const QRectF target(QPointF((m_size.width() - scaled.width()) / 2.0, y), scaled);
        if (radius) {
            // A brush draws smooth edges, a clip would leave steps
            QBrush brush(m_image);
            QTransform transform;
            transform.translate(target.x(), target.y());
            transform.scale(target.width() / m_image.width(), target.height() / m_image.height());
            brush.setTransform(transform);
            painter.setPen(Qt::NoPen);
            painter.setBrush(brush);
            const QRectF all(QPointF(), m_size);
            if (radius < 0)
                painter.drawEllipse(all);
            else
                painter.drawRoundedRect(all, radius, radius);
        } else {
            painter.drawImage(target, m_image);
        }
        painter.end();
        m_image = result;
    }

    QString m_id;
    QSize m_size;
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
    auto *response = new Response(id, requestedSize);
    m_threads.start(response);
    return response;
}

QString Pictures::file(const QString &path, int radius, int version)
{
    return path.isEmpty() ? QString() : address("file", radius, version, path);
}

QString Pictures::whole(const QString &path)
{
    return path.isEmpty() ? QString() : address("whole", 0, 0, path);
}

QString Pictures::preview(const QString &key, int radius)
{
    return key.isEmpty() ? QString() : address("preview", radius, 0, key);
}

QString Pictures::page(const QString &key, int radius)
{
    return key.isEmpty() ? QString() : address("page", radius, 0, key);
}

QString Pictures::tile(const QColor &color)
{
    return address("tile", 0, 0, color.name(QColor::HexArgb));
}

QString Pictures::qr(const QString &bits, const QString &color)
{
    return bits.isEmpty() ? QString() : address("qr", 0, 0, color + u',' + bits);
}
