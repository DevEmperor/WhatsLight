#include "pictureeditor.h"

#include "outbox.h"

#include <QFontMetricsF>
#include <QGuiApplication>
#include <QImageReader>
#include <QPainter>
#include <QPainterPath>
#include <QQuickWindow>
#include <QtMath>

using namespace Qt::StringLiterals;

namespace {
// More than WhatsApp sends in HD would only cost time
constexpr int longestEdge = 4096;

QPen linePen(const QBrush &brush, qreal width)
{
    return QPen(brush, width, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin);
}

// Smooth through the middles between the points
QPainterPath curve(const QPolygonF &points)
{
    QPainterPath path(points.first());
    for (qsizetype i = 1; i + 1 < points.size(); ++i)
        path.quadTo(points[i], (points[i] + points[i + 1]) / 2);
    path.lineTo(points.last() + QPointF(points.size() == 1 ? 0.1 : 0, 0));
    return path;
}

// Coarse squares, too large to read anything
QImage blurred(const QImage &picture)
{
    const int cell = qMax(8, qMax(picture.width(), picture.height()) / 60);
    const QSize small(qMax(1, picture.width() / cell), qMax(1, picture.height() / cell));
    return picture.scaled(small, Qt::IgnoreAspectRatio, Qt::SmoothTransformation).scaled(picture.size(), Qt::IgnoreAspectRatio, Qt::FastTransformation);
}
}

PictureEditor::PictureEditor(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAcceptedMouseButtons(Qt::LeftButton);
    setAntialiasing(true);
    connect(this, &PictureEditor::toolChanged, this, [this] { setCursor(m_tool.isEmpty() ? Qt::ArrowCursor : Qt::CrossCursor); });
}

void PictureEditor::setPath(const QString &path)
{
    if (m_path == path)
        return;
    m_path = path;
    m_steps.clear();
    m_undone.clear();
    m_drawing = false;
    m_original = {};
    if (!path.isEmpty()) {
        QImageReader reader(path);
        reader.setAutoTransform(true);
        reader.setDecideFormatFromContent(true);
        if (const QSize size = reader.size(); size.isValid() && qMax(size.width(), size.height()) > longestEdge)
            reader.setScaledSize(size.scaled(longestEdge, longestEdge, Qt::KeepAspectRatio));
        m_original = reader.read().convertToFormat(QImage::Format_ARGB32_Premultiplied);
    }
    m_picture = m_original;
    Q_EMIT pathChanged();
    changed();
}

QRectF PictureEditor::area() const
{
    if (m_picture.isNull())
        return {};
    const QSizeF size = QSizeF(m_picture.size()).scaled(this->size(), Qt::KeepAspectRatio);
    return QRectF(QPointF((width() - size.width()) / 2, (height() - size.height()) / 2), size);
}

QPointF PictureEditor::toPicture(const QPointF &point) const
{
    const QRectF rect = area();
    return (point - rect.topLeft()) * (m_picture.width() / qMax(1.0, rect.width()));
}

void PictureEditor::changed()
{
    Q_EMIT edited();
    Q_EMIT areaChanged();
    update();
}

void PictureEditor::add(const Step &step)
{
    if (m_picture.isNull())
        return;
    apply(m_picture, step);
    m_steps.append(step);
    m_undone.clear();
    changed();
}

void PictureEditor::draw(QPainter &painter, const QImage &picture, const Step &step)
{
    if (step.points.isEmpty())
        return;
    painter.setRenderHint(QPainter::Antialiasing);
    painter.setBrush(Qt::NoBrush);
    painter.setPen(linePen(step.color, step.width));
    const QPointF from = step.points.first();
    const QPointF to = step.points.last();
    if (step.what == "pen"_L1) {
        painter.drawPath(curve(step.points));
    } else if (step.what == "marker"_L1) {
        QColor color = step.color;
        color.setAlphaF(0.4F);
        painter.setPen(linePen(color, step.width * 3));
        painter.drawPath(curve(step.points));
    } else if (step.what == "blur"_L1) {
        painter.setPen(linePen(QBrush(blurred(picture)), step.width * 4));
        painter.drawPath(curve(step.points));
    } else if (step.what == "line"_L1) {
        painter.drawLine(from, to);
    } else if (step.what == "arrow"_L1) {
        painter.drawLine(from, to);
        const qreal angle = qAtan2(from.y() - to.y(), from.x() - to.x());
        const qreal length = step.width * 4;
        for (const qreal side : {-0.5, 0.5})
            painter.drawLine(to, to + QPointF(qCos(angle + side), qSin(angle + side)) * length);
    } else if (step.what == "box"_L1) {
        painter.drawRect(QRectF(from, to).normalized());
    } else if (step.what == "circle"_L1) {
        painter.drawEllipse(QRectF(from, to).normalized());
    } else if (step.what == "text"_L1) {
        QFont font = QGuiApplication::font();
        font.setPixelSize(qMax(1, qRound(step.width)));
        font.setBold(true);
        painter.setFont(font);
        const QFontMetricsF metrics(font);
        // A soft edge keeps the text readable on any ground
        QPointF at = from + QPointF(0, metrics.ascent());
        for (const QString &line : step.text.split(u'\n')) {
            painter.setPen(step.color.lightnessF() > 0.5F ? QColor(0, 0, 0, 90) : QColor(255, 255, 255, 90));
            painter.drawText(at + QPointF(1, 1) * qMax(1.0, step.width / 24), line);
            painter.setPen(step.color);
            painter.drawText(at, line);
            at.ry() += metrics.lineSpacing();
        }
    }
}

void PictureEditor::apply(QImage &picture, const Step &step)
{
    if (step.what == "turn"_L1) {
        picture = picture.transformed(QTransform().rotate(90));
    } else if (step.what == "mirror"_L1) {
        picture = picture.flipped(Qt::Horizontal);
    } else if (step.what == "crop"_L1) {
        const QRect rect = QRectF(step.points.first(), step.points.last()).toRect() & picture.rect();
        if (rect.width() > 0 && rect.height() > 0)
            picture = picture.copy(rect);
    } else {
        const QImage before = step.what == "blur"_L1 ? picture : QImage();
        QPainter painter(&picture);
        draw(painter, before, step);
    }
}

void PictureEditor::turn()
{
    add({.what = u"turn"_s, .points = {}, .color = {}, .width = 0, .text = {}});
}

void PictureEditor::mirror()
{
    add({.what = u"mirror"_s, .points = {}, .color = {}, .width = 0, .text = {}});
}

void PictureEditor::crop(const QRectF &rect)
{
    const QRectF part = QRectF(toPicture(rect.topLeft()), toPicture(rect.bottomRight())) & QRectF(m_picture.rect());
    if (part.width() >= 8 && part.height() >= 8 && part.toRect() != m_picture.rect())
        add({.what = u"crop"_s, .points = {part.topLeft(), part.bottomRight()}, .color = {}, .width = 0, .text = {}});
}

void PictureEditor::write(const QString &text, const QPointF &at, qreal height)
{
    if (text.trimmed().isEmpty() || m_picture.isNull())
        return;
    const qreal size = height * m_picture.width() / qMax(1.0, area().width());
    add({.what = u"text"_s, .points = {toPicture(at)}, .color = m_ink, .width = size, .text = text});
}

void PictureEditor::undo()
{
    if (m_steps.isEmpty())
        return;
    m_undone.append(m_steps.takeLast());
    m_picture = m_original;
    for (const Step &step : std::as_const(m_steps))
        apply(m_picture, step);
    changed();
}

void PictureEditor::redo()
{
    if (m_undone.isEmpty())
        return;
    const Step step = m_undone.takeLast();
    apply(m_picture, step);
    m_steps.append(step);
    changed();
}

QString PictureEditor::save(bool transparent)
{
    if (m_steps.isEmpty() || m_picture.isNull())
        return m_path;
    const QString target = Outbox::newFile(u"Image"_s, transparent || m_original.hasAlphaChannel() ? u"png"_s : u"jpg"_s);
    return m_picture.save(target, nullptr, target.endsWith("jpg"_L1) ? 94 : -1) ? target : m_path;
}

void PictureEditor::paint(QPainter *painter)
{
    if (m_picture.isNull())
        return;
    const QRectF rect = area();
    painter->setRenderHint(QPainter::SmoothPixmapTransform);
    painter->drawImage(rect, m_picture);
    if (!m_drawing)
        return;
    painter->setClipRect(rect);
    painter->translate(rect.topLeft());
    const qreal scale = rect.width() / m_picture.width();
    painter->scale(scale, scale);
    draw(*painter, m_picture, m_current);
}

void PictureEditor::mousePressEvent(QMouseEvent *event)
{
    if (m_tool.isEmpty() || !area().contains(event->position())) {
        event->ignore();
        return;
    }
    const qreal edge = qMin(m_picture.width(), m_picture.height());
    m_current = {.what = m_tool, .points = {toPicture(event->position())}, .color = m_ink, .width = qMax(1.0, edge * m_thickness), .text = {}};
    m_drawing = true;
    update();
}

void PictureEditor::mouseMoveEvent(QMouseEvent *event)
{
    if (!m_drawing)
        return;
    const QPointF point = toPicture(event->position());
    const bool line = m_tool == "pen"_L1 || m_tool == "marker"_L1 || m_tool == "blur"_L1;
    if (!line && m_current.points.size() > 1)
        m_current.points.last() = point;
    else if (QLineF(m_current.points.last(), point).length() > 1)
        m_current.points.append(point);
    update();
}

void PictureEditor::mouseReleaseEvent(QMouseEvent *)
{
    if (!m_drawing)
        return;
    m_drawing = false;
    const bool line = m_tool == "pen"_L1 || m_tool == "marker"_L1 || m_tool == "blur"_L1;
    if (line || m_current.points.size() > 1)
        add(m_current);
    else
        update();
}

void PictureEditor::geometryChange(const QRectF &now, const QRectF &before)
{
    QQuickPaintedItem::geometryChange(now, before);
    Q_EMIT areaChanged();
    update();
}
