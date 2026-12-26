#include "waveform.h"

#include <QQuickWindow>
#include <QSGGeometryNode>
#include <QSGVertexColorMaterial>
#include <array>
#include <cmath>

namespace {
// Of a bar and from one to the next, before they are fitted to the pixels of the screen
constexpr double usualWidth = 2;
constexpr double usualDistance = 4;
constexpr int slices = 6;                // steps of a rounded bar end
constexpr int around = 2 * (slices + 1); // points of an outline

struct Tint {
    float r, g, b, a;
};

// Vertex colours are expected premultiplied
Tint tint(const QColor &color)
{
    const float alpha = color.alphaF();
    return {color.redF() * alpha, color.greenF() * alpha, color.blueF() * alpha, alpha};
}
Tint mix(const Tint &a, const Tint &b, float share)
{
    const auto between = [share](float x, float y) { return x + (y - x) * share; };
    return {between(a.r, b.r), between(a.g, b.g), between(a.b, b.b), between(a.a, b.a)};
}
void put(QSGGeometry::ColoredPoint2D *&vertex, double x, double y, const Tint &c, float strength = 1)
{
    const auto byte = [strength](float value) { return uchar(std::lround(value * strength * 255)); };
    (vertex++)->set(float(x), float(y), byte(c.r), byte(c.g), byte(c.b), byte(c.a));
}
} // namespace

Waveform::Waveform(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents);
}

QSGNode *Waveform::updatePaintNode(QSGNode *old, UpdatePaintNodeData *)
{
    auto *node = static_cast<QSGGeometryNode *>(old);
    // Bars of whole pixels at whole pixels, otherwise some look wider or paler than others
    const double scale = window() ? window()->effectiveDevicePixelRatio() : 1;
    const double pixel = 1 / scale;
    const double barWidth = std::max(1.0, std::round(usualWidth * scale)) * pixel;
    const double barDistance = std::max(barWidth + pixel, std::round(usualDistance * scale) * pixel);
    const double place = mapToScene({}).x() * scale;
    const double shift = (std::round(place) - place) * pixel;
    const int bars = m_samples.isEmpty() ? 0 : int((width() + barDistance - barWidth) / barDistance);
    if (bars <= 0) {
        delete node;
        return nullptr;
    }
    // Every bar is a fan with a soft edge of one pixel around it
    constexpr int points = 1 + 2 * around;
    constexpr int triangles = 3 * around;
    if (!node) {
        node = new QSGGeometryNode;
        auto *geometry =
            new QSGGeometry(QSGGeometry::defaultAttributes_ColoredPoint2D(), 0, 0, QSGGeometry::UnsignedShortType);
        geometry->setDrawingMode(QSGGeometry::DrawTriangles);
        node->setGeometry(geometry);
        node->setMaterial(new QSGVertexColorMaterial);
        node->setFlags(QSGNode::OwnsGeometry | QSGNode::OwnsMaterial);
    }
    QSGGeometry *geometry = node->geometry();
    geometry->allocate(bars * points, bars * triangles * 3);
    auto *vertex = geometry->vertexDataAsColoredPoint2D();
    quint16 *index = geometry->indexDataAsUShort();
    const Tint normal = tint(m_color);
    const Tint played = tint(m_playedColor);
    const double radius = barWidth / 2;
    std::array<QPointF, around> ways; // from the middle of a round end to its edge
    for (int i = 0; i <= slices; ++i) {
        const double angle = M_PI * i / slices;
        ways[size_t(i)] = {-std::cos(angle), -std::sin(angle)};
        ways[size_t(slices + 1 + i)] = {std::cos(angle), std::sin(angle)};
    }
    for (int bar = 0; bar < bars; ++bar) {
        const double left = bar * barDistance + shift;
        const int sample = qBound<int>(0, m_samples[int(qint64(bar) * m_samples.size() / bars)], 100);
        const double half = std::max(barWidth, height() * sample / 100) / 2;
        const double share = (m_progress * width() - bar * barDistance) / barWidth;
        const Tint c = mix(normal, played, float(qBound(0.0, share, 1.0)));
        const QPointF middle(left + radius, height() / 2);
        const quint16 first = quint16(bar * points);
        put(vertex, middle.x(), middle.y(), c);
        for (int at = 0; at < around; ++at) {
            const QPointF &way = ways[size_t(at)];
            const double end = middle.y() + (at <= slices ? radius - half : half - radius);
            put(vertex, middle.x() + way.x() * (radius - pixel / 2), end + way.y() * (radius - pixel / 2), c);
            put(vertex, middle.x() + way.x() * (radius + pixel / 2), end + way.y() * (radius + pixel / 2), c, 0);
            const quint16 inner = quint16(first + 1 + 2 * at);
            const quint16 next = quint16(first + 1 + 2 * ((at + 1) % around));
            for (const quint16 corner : {first, inner, next, inner, quint16(inner + 1), next, next, quint16(inner + 1), quint16(next + 1)})
                *index++ = corner;
        }
    }
    node->markDirty(QSGNode::DirtyGeometry);
    return node;
}
