#include "demoimages.h"

#include <QPainter>
#include <QPainterPath>
#include <QRandomGenerator>
#include <QThread>

namespace {
constexpr QRgb personColors[] = {0xffc98f6b, 0xff6fa287, 0xff8d86c9, 0xffd0a04a, 0xffb9718f, 0xff5f93b8};

QImage paintPerson(int number, QSize size)
{
    if (size.isEmpty())
        size = {96, 96};
    QImage image(size, QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::transparent);
    QPainter painter(&image);
    painter.setRenderHint(QPainter::Antialiasing);
    painter.scale(size.width() / 48.0, size.height() / 48.0);
    QPainterPath circle;
    circle.addEllipse(0, 0, 48, 48);
    painter.setClipPath(circle);
    const QColor color(personColors[number % 6]);
    painter.fillPath(circle, color);
    painter.setPen(Qt::NoPen);
    painter.setBrush(color.lighter(165));
    painter.drawEllipse(QPointF(24, 19), 8.5, 9.5);
    painter.drawEllipse(QPointF(24, 47), 17, 15);
    return image;
}

QImage paintPhoto(int number, QSize size)
{
    if (size.isEmpty())
        size = {660, 495};
    QRandomGenerator random(quint32(number) + 7);
    QImage image(size, QImage::Format_RGB32);
    QPainter painter(&image);
    painter.setRenderHint(QPainter::Antialiasing);
    const int hue = random.bounded(360);
    const double w = size.width();
    const double h = size.height();
    QLinearGradient sky(0, 0, 0, h * 0.75);
    sky.setColorAt(0, QColor::fromHsv(hue, 95, 225));
    sky.setColorAt(1, QColor::fromHsv((hue + 40) % 360, 45, 250));
    painter.fillRect(image.rect(), sky);
    painter.setPen(Qt::NoPen);
    painter.setBrush(QColor(255, 250, 225, 230));
    painter.drawEllipse(QPointF(w * (0.2 + random.bounded(0.6)), h * 0.25), w * 0.06, w * 0.06);
    // Three rows of hills, the closest one is the darkest
    for (int layer = 0; layer < 3; ++layer) {
        const double base = h * (0.5 + layer * 0.16);
        QPainterPath hill(QPointF(0, h));
        hill.lineTo(0, base);
        for (double x = 0; x < w;) {
            const double step = w * (0.16 + random.bounded(0.2));
            hill.quadTo(x + step / 2, base - h * (0.05 + random.bounded(0.22)), x + step, base);
            x += step;
        }
        hill.lineTo(w * 1.5, h);
        painter.setBrush(QColor::fromHsv((hue + 90) % 360, 70 + layer * 35, 190 - layer * 50));
        painter.drawPath(hill);
    }
    return image;
}

class DemoResponse : public QQuickImageResponse, public QRunnable
{
public:
    DemoResponse(const QString &id, const QSize &size)
        : m_id(id)
        , m_size(size)
    {
        setAutoDelete(false);
    }

    QQuickTextureFactory *textureFactory() const override
    {
        return QQuickTextureFactory::textureFactoryForImage(m_image);
    }

    void run() override
    {
        const int number = m_id.section(u'/', 1).toInt();
        if (m_id.startsWith(u"person")) {
            m_image = paintPerson(number, m_size);
        } else {
            QThread::msleep(20 + number % 7 * 25);
            m_image = paintPhoto(number, m_size);
        }
        Q_EMIT finished();
    }

private:
    QString m_id;
    QSize m_size;
    QImage m_image;
};
} // namespace

DemoImages::DemoImages()
{
    m_threads.setMaxThreadCount(4);
}

void DemoImages::stop()
{
    m_threads.clear();
    m_threads.waitForDone();
}

QQuickImageResponse *DemoImages::requestImageResponse(const QString &id, const QSize &requestedSize)
{
    auto *response = new DemoResponse(id, requestedSize);
    m_threads.start(response);
    return response;
}
