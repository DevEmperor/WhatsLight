#include "waveform.h"

#include <QSGGeometryNode>
#include <QSGVertexColorMaterial>
#include <cmath>

namespace {
constexpr double barWidth = 2;
constexpr double barDistance = 4;
constexpr int slices = 4; // steps of a rounded bar end

struct Tint {
    uchar r, g, b, a;
};

// Vertex colours are expected premultiplied
Tint tint(const QColor &color)
{
    const float alpha = color.alphaF();
    return {uchar(color.red() * alpha), uchar(color.green() * alpha), uchar(color.blue() * alpha),
            uchar(color.alpha())};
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
    const int bars = m_samples.isEmpty() ? 0 : int((width() + barDistance - barWidth) / barDistance);
    if (bars <= 0) {
        delete node;
        return nullptr;
    }
    // Every bar is a strip of quads: a round end, the straight part, a round end
    constexpr int quads = 2 * slices + 1;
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
    geometry->allocate(bars * (quads + 1) * 2, bars * quads * 6);
    auto *vertex = geometry->vertexDataAsColoredPoint2D();
    quint16 *index = geometry->indexDataAsUShort();
    const Tint normal = tint(m_color);
    const Tint played = tint(m_playedColor);
    constexpr double radius = barWidth / 2;
    int first = 0;
    for (int bar = 0; bar < bars; ++bar) {
        const double left = bar * barDistance;
        const int sample = qBound<int>(0, m_samples[int(qint64(bar) * m_samples.size() / bars)], 100);
        const double barHeight = qMax(barWidth, height() * sample / 100);
        const double top = (height() - barHeight) / 2;
        const Tint c = (left + radius) / width() < m_progress ? played : normal;
        const auto edge = [&](double y, double half) {
            (vertex++)->set(float(left + radius - half), float(y), c.r, c.g, c.b, c.a);
            (vertex++)->set(float(left + radius + half), float(y), c.r, c.g, c.b, c.a);
        };
        for (int i = 0; i <= slices; ++i) {
            const double angle = M_PI_2 * i / slices;
            edge(top + radius * (1 - std::cos(angle)), radius * std::sin(angle));
        }
        for (int i = slices; i >= 0; --i) {
            const double angle = M_PI_2 * i / slices;
            edge(top + barHeight - radius * (1 - std::cos(angle)), radius * std::sin(angle));
        }
        for (int quad = 0; quad < quads; ++quad) {
            const quint16 a = quint16(first + quad * 2);
            for (const int corner : {0, 1, 2, 1, 3, 2})
                *index++ = quint16(a + corner);
        }
        first += (quads + 1) * 2;
    }
    node->markDirty(QSGNode::DirtyGeometry);
    return node;
}
