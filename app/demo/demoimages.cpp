#include "demoimages.h"

#include <QDir>
#include <QImage>
#include <QPainter>
#include <QPainterPath>
#include <QPdfWriter>
#include <QRandomGenerator>

using namespace Qt::StringLiterals;

namespace {
QPainter &smooth(QPainter &painter)
{
    painter.setRenderHint(QPainter::Antialiasing);
    painter.setPen(Qt::NoPen);
    return painter;
}

QImage landscape(int number, QSize size)
{
    QRandomGenerator random(quint32(number) + 7);
    QImage image(size, QImage::Format_RGB32);
    QPainter painter(&image);
    smooth(painter);
    const int hue = number ? random.bounded(360) : 205;
    const double w = size.width();
    const double h = size.height();
    QLinearGradient sky(0, 0, 0, h * 0.75);
    sky.setColorAt(0, QColor::fromHsv(hue, 110, 225));
    sky.setColorAt(1, QColor::fromHsv((hue + 180) % 360, 40, 250));
    painter.fillRect(image.rect(), sky);
    painter.setBrush(QColor(255, 250, 225, 230));
    painter.drawEllipse(QPointF(w * (0.2 + random.bounded(0.6)), h * 0.25), w * 0.05, w * 0.05);
    // Three rows of hills, the closest one is the darkest
    for (int layer = 0; layer < 3; ++layer) {
        const double base = h * (0.5 + layer * 0.14);
        QPainterPath hill(QPointF(0, h));
        hill.lineTo(0, base);
        for (double x = 0; x < w;) {
            const double step = w * (0.16 + random.bounded(0.2));
            hill.quadTo(x + step / 2, base - h * (0.05 + random.bounded(0.22)), x + step, base);
            x += step;
        }
        hill.lineTo(w * 1.5, h);
        painter.setBrush(QColor::fromHsv((hue + 290 - layer * 12) % 360, 60 + layer * 35, 185 - layer * 45));
        painter.drawPath(hill);
    }
    return image;
}

QImage lake()
{
    QImage image = landscape(0, {1600, 1067});
    QPainter painter(&image);
    smooth(painter);
    QLinearGradient water(0, 740, 0, 1067);
    water.setColorAt(0, QColor(0x9f, 0xcd, 0xe3));
    water.setColorAt(1, QColor(0x2f, 0x78, 0x9c));
    painter.setBrush(water);
    painter.drawRect(0, 740, 1600, 327);
    painter.setBrush(QColor(255, 255, 255, 60));
    for (int i = 0; i < 26; ++i)
        painter.drawRoundedRect(QRectF((i * 377) % 1500, 760 + i * 11, 90 + i * 7, 4), 2, 2);
    // A jetty and a boat
    painter.setBrush(QColor(0x6d, 0x4c, 0x36));
    painter.drawPolygon(QPolygonF({{120, 1067}, {420, 1067}, {500, 800}, {440, 800}}));
    painter.setBrush(QColor(0xb8, 0x3a, 0x2f));
    painter.drawPolygon(QPolygonF({{930, 850}, {1230, 850}, {1180, 905}, {970, 905}}));
    return image;
}

QImage cake()
{
    QImage image(1200, 900, QImage::Format_RGB32);
    image.fill(QColor(0xf3, 0xe4, 0xd2));
    QPainter painter(&image);
    smooth(painter);
    painter.setBrush(QColor(0xc9, 0x9b, 0x73));
    painter.drawRect(0, 620, 1200, 280);
    painter.setBrush(QColor(0xff, 0xff, 0xff));
    painter.drawEllipse(QPointF(600, 690), 430, 90);
    painter.setBrush(QColor(0xe8, 0xb8, 0x4b));
    painter.drawRoundedRect(QRectF(300, 380, 600, 290), 40, 40);
    painter.setBrush(QColor(0xff, 0xf6, 0xd8));
    painter.drawRoundedRect(QRectF(290, 340, 620, 120), 60, 60);
    for (int i = 0; i < 7; ++i)
        painter.drawRoundedRect(QRectF(310 + i * 86, 400, 50, 90 + i * 37 % 70), 25, 25);
    for (int i = 0; i < 6; ++i) {
        painter.setBrush(QColor(0xf5, 0xd6, 0x30));
        painter.drawEllipse(QPointF(370 + i * 92, 342), 34, 24);
        painter.setBrush(QColor(0xfd, 0xf0, 0x9a));
        painter.drawEllipse(QPointF(370 + i * 92, 342), 24, 16);
    }
    return image;
}

QImage street()
{
    QImage image(1200, 900, QImage::Format_RGB32);
    QPainter painter(&image);
    smooth(painter);
    QLinearGradient sky(0, 0, 0, 900);
    sky.setColorAt(0, QColor(0x3d, 0x4a, 0x7a));
    sky.setColorAt(1, QColor(0xf2, 0xa6, 0x6b));
    painter.fillRect(image.rect(), sky);
    const QRgb walls[] = {0xffc96f4a, 0xffe0b265, 0xff7f9c8a, 0xffb9596a, 0xffd9cbb0, 0xff6c86a6};
    for (int i = 0; i < 6; ++i) {
        const int top = 230 + i * 71 % 170;
        painter.setBrush(QColor(walls[i]));
        painter.drawRect(i * 200, top, 200, 900 - top);
        painter.setBrush(QColor(0x5d, 0x36, 0x2c));
        painter.drawPolygon(QPolygonF({QPointF(i * 200 - 8, top), QPointF(i * 200 + 100, top - 90), QPointF(i * 200 + 208, top)}));
        for (int y = top + 50; y < 640; y += 110) {
            for (int x = 0; x < 2; ++x) {
                painter.setBrush((i + x + y) % 3 ? QColor(0xff, 0xe3, 0x9a) : QColor(0x3c, 0x3a, 0x4a));
                painter.drawRoundedRect(QRectF(i * 200 + 34 + x * 82, y, 50, 68), 4, 4);
            }
        }
    }
    painter.setBrush(QColor(0x54, 0x4e, 0x55));
    painter.drawRect(0, 740, 1200, 160);
    return image;
}

QImage dinner()
{
    QImage image(1200, 900, QImage::Format_RGB32);
    image.fill(QColor(0x7c, 0x53, 0x3a));
    QPainter painter(&image);
    smooth(painter);
    for (int i = 0; i < 6; ++i) {
        painter.setBrush(QColor(0x86, 0x5b, 0x41));
        painter.drawRect(0, i * 160, 1200, 150);
    }
    const auto plate = [&painter](QPointF middle, double radius, QRgb food, QRgb more) {
        painter.setBrush(QColor(0xf7, 0xf4, 0xee));
        painter.drawEllipse(middle, radius, radius);
        painter.setBrush(QColor(0xe6, 0xe0, 0xd6));
        painter.drawEllipse(middle, radius * 0.72, radius * 0.72);
        QRandomGenerator random(quint32(middle.x()));
        for (int i = 0; i < 26; ++i) {
            painter.setBrush(QColor(i % 3 ? food : more));
            const QPointF at(random.bounded(1.0) - 0.5, random.bounded(1.0) - 0.5);
            painter.drawEllipse(middle + at * radius, radius * 0.13, radius * 0.1);
        }
    };
    plate({360, 330}, 240, 0xffd8683c, 0xff5b8c3e);
    plate({860, 590}, 250, 0xffe5b43c, 0xffb8402f);
    plate({920, 180}, 130, 0xff6fa04a, 0xffd64f3c);
    painter.setBrush(QColor(0x9d, 0x2b, 0x3a));
    painter.drawEllipse(QPointF(330, 730), 82, 82);
    return image;
}

QImage cat()
{
    QImage image(900, 1200, QImage::Format_RGB32);
    image.fill(QColor(0xb7, 0xcf, 0xc9));
    QPainter painter(&image);
    smooth(painter);
    painter.setBrush(QColor(0x6f, 0x8f, 0xa8));
    painter.drawRoundedRect(QRectF(-60, 780, 1020, 520), 90, 90);
    const QColor fur(0xd9, 0x8b, 0x45);
    painter.setBrush(fur);
    painter.drawEllipse(QPointF(450, 930), 290, 280);
    painter.drawEllipse(QPointF(450, 560), 220, 195);
    painter.drawPolygon(QPolygonF({{255, 500}, {262, 270}, {420, 400}}));
    painter.drawPolygon(QPolygonF({{645, 500}, {638, 270}, {480, 400}}));
    painter.setBrush(QColor(0xf6, 0xe3, 0xcb));
    painter.drawEllipse(QPointF(450, 640), 105, 78);
    painter.drawEllipse(QPointF(450, 960), 160, 200);
    painter.setBrush(QColor(0xb8, 0x6c, 0x2e));
    for (int i = -1; i <= 1; ++i)
        painter.drawRoundedRect(QRectF(438 + i * 56, 385, 24, 90), 12, 12);
    for (const int x : {365, 535}) {
        painter.setBrush(QColor(0x9c, 0xc2, 0x5a));
        painter.drawEllipse(QPointF(x, 545), 38, 38);
        painter.setBrush(QColor(0x1c, 0x1c, 0x1c));
        painter.drawEllipse(QPointF(x, 545), 13, 33);
    }
    painter.setBrush(QColor(0xc9, 0x5f, 0x6b));
    painter.drawPolygon(QPolygonF({{425, 606}, {475, 606}, {450, 634}}));
    return image;
}

QImage portrait(QRgb ground, QRgb skin, QRgb hair, QRgb shirt, bool longHair)
{
    QImage image(400, 400, QImage::Format_RGB32);
    QPainter painter(&image);
    smooth(painter);
    QLinearGradient back(0, 0, 400, 400);
    back.setColorAt(0, QColor(ground).lighter(118));
    back.setColorAt(1, QColor(ground));
    painter.fillRect(image.rect(), back);
    painter.setBrush(QColor(hair));
    if (longHair)
        painter.drawRoundedRect(QRectF(108, 92, 184, 236), 88, 88);
    else
        painter.drawEllipse(QPointF(200, 142), 86, 76);
    painter.setBrush(QColor(shirt));
    painter.drawEllipse(QPointF(200, 420), 160, 130);
    painter.setBrush(QColor(skin).darker(112));
    painter.drawRoundedRect(QRectF(170, 220, 60, 90), 28, 28);
    painter.setBrush(QColor(skin));
    painter.drawEllipse(QPointF(200, 178), 70, 82);
    // The hair in front
    QPainterPath front;
    front.moveTo(128, 172);
    front.cubicTo(126, 70, 274, 70, 272, 172);
    front.cubicTo(258, 122, 214, 116, 176, 126);
    front.cubicTo(150, 132, 134, 146, 128, 172);
    painter.setBrush(QColor(hair));
    painter.drawPath(front);
    painter.setBrush(QColor(0x2b, 0x24, 0x22));
    painter.drawEllipse(QPointF(174, 184), 6, 7);
    painter.drawEllipse(QPointF(226, 184), 6, 7);
    painter.setBrush(Qt::NoBrush);
    painter.setPen(QPen(QColor(0x9c, 0x4a, 0x42), 5, Qt::SolidLine, Qt::RoundCap));
    painter.drawArc(QRectF(174, 196, 52, 34), 200 * 16, 140 * 16);
    return image;
}
} // namespace

void writeDemoPictures(const QString &folder)
{
    const QString target = folder + u"/state/pictures/"_s;
    QDir().mkpath(target);
    const auto save = [&target](const QString &name, const QImage &image) {
        image.save(target + name + u".jpg"_s, "JPEG", 88);
    };
    save(u"lake"_s, lake());
    save(u"cake"_s, cake());
    save(u"street"_s, street());
    save(u"dinner"_s, dinner());
    save(u"cat"_s, cat());
    save(u"emma"_s, portrait(0xffe5a48c, 0xfff2c9ac, 0xff7a4326, 0xff3f6f73, true));
    save(u"noah"_s, portrait(0xff7fa9c9, 0xffc68f6b, 0xff2b211d, 0xffe0b04a, false));
    save(u"mia"_s, portrait(0xff9cc49a, 0xfff6d4bd, 0xffe0b45c, 0xffb9506a, true));
    save(u"olivia r."_s, portrait(0xffc7a5d8, 0xff8d5a3f, 0xff1e1614, 0xfff0ece4, true));
    save(u"grace"_s, portrait(0xfff0c36a, 0xffeec2a2, 0xffc9c5c0, 0xff4a5a8a, false));

    QPdfWriter pdf(target + u"tickets.pdf"_s);
    QPainter painter(&pdf);
    const int line = pdf.height() / 32;
    painter.fillRect(QRect(0, 0, pdf.width(), line * 3), QColor(0xff1f6f54));
    painter.setPen(Qt::white);
    painter.setFont(QFont(u"sans-serif"_s, 24, QFont::Bold));
    painter.drawText(QRect(line, 0, pdf.width(), line * 3), Qt::AlignVCenter, u"Lakeside Railway"_s);
    painter.setPen(Qt::black);
    painter.setFont(QFont(u"sans-serif"_s, 16));
    const QStringList lines{u"Return ticket, 4 adults, second class"_s, u"8:12   Central station – Lakeside"_s,
                            u"17:20   Lakeside – Central station"_s, u"Coach 4, seats 41 to 44"_s};
    for (qsizetype i = 0; i < lines.size(); ++i)
        painter.drawText(QRect(line, line * (4 + 2 * int(i)), pdf.width(), line), Qt::AlignVCenter, lines[i]);
    pdf.newPage();
    painter.drawText(QRect(0, 0, pdf.width(), pdf.height()), Qt::AlignCenter, u"Terms and conditions"_s);
}

void writeDemoPhotos(const QString &folder, int count)
{
    for (int i = 0; i < count; ++i)
        landscape(i + 1, i % 3 ? QSize(1200, 900) : QSize(900, 1200)).save(u"%1/photo-%2.jpg"_s.arg(folder).arg(i), "JPEG", 85);
}
