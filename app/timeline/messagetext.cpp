#include "messagetext.h"

#include <QFontDatabase>
#include <QFontMetricsF>
#include <QQuickWindow>
#include <QSGTextNode>
#include <cmath>

namespace {
// Messages of up to three emoji are shown larger
constexpr double emojiSizes[] = {0, 42, 36, 30};
} // namespace

MessageText::MessageText(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents);
    m_layout.setCacheEnabled(true);
}

void MessageText::setMessage(MessageData *message)
{
    if (m_message == message)
        return;
    if (m_message)
        m_message->disconnect(this);
    m_message = message;
    if (m_message)
        connect(m_message, &MessageData::changed, this, &MessageText::shape);
    shape();
    Q_EMIT messageChanged();
}

void MessageText::setFont(const QFont &font)
{
    if (m_font == font)
        return;
    m_font = font;
    m_text.clear();
    shape();
    Q_EMIT fontChanged();
}

void MessageText::setLineHeight(qreal height)
{
    if (m_lineHeight == height)
        return;
    m_lineHeight = height;
    breakLines();
    Q_EMIT fontChanged();
}

void MessageText::setMaximumWidth(qreal width)
{
    if (m_maximumWidth == width)
        return;
    // Most messages are a single short line and look the same at every width
    const bool same = m_lines == 1 && m_widest <= width && m_widest <= m_maximumWidth;
    m_maximumWidth = width;
    if (same)
        resize();
    else
        breakLines();
    Q_EMIT maximumWidthChanged();
}

void MessageText::setMetaWidth(qreal width)
{
    if (m_metaWidth == width)
        return;
    m_metaWidth = width;
    resize();
    Q_EMIT metaWidthChanged();
}

void MessageText::setColor(const QColor &color)
{
    if (m_color == color)
        return;
    m_color = color;
    m_dirty = true;
    update();
    Q_EMIT colorsChanged();
}

void MessageText::setLinkColor(const QColor &color)
{
    if (m_linkColor == color)
        return;
    m_linkColor = color;
    m_text.clear();
    shape();
    Q_EMIT colorsChanged();
}

QString MessageText::linkAt(qreal x, qreal y) const
{
    const int index = int(y / lineHeightNow());
    if (y < 0 || index >= m_layout.lineCount())
        return {};
    const QTextLine line = m_layout.lineAt(index);
    if (x < 0 || x > line.naturalTextWidth())
        return {};
    const int position = line.xToCursor(x, QTextLine::CursorOnCharacter);
    for (const TextSpan &span : m_spans) {
        if ((span.styles & (TextSpan::Link | TextSpan::Mention)) && position >= span.start
            && position < span.start + span.length)
            return m_layout.text().mid(span.start, span.length);
    }
    return {};
}

void MessageText::componentComplete()
{
    QQuickItem::componentComplete();
    shape();
}

double MessageText::lineHeightNow() const
{
    return m_emojiOnly ? std::ceil(emojiSizes[m_emojiOnly] * 1.2) : m_lineHeight;
}

void MessageText::shape()
{
    if (!isComponentComplete() || !m_message)
        return;
    const Message &message = m_message->message();
    // The other properties of a message change far more often than its text
    if (m_lines && !m_text.isEmpty() && m_text == message.text && m_spans == message.spans)
        return;
    m_text = message.text;
    m_spans = message.spans;
    m_emojiOnly = qMin<int>(message.emojiOnly, 3);

    QFont font = m_font;
    if (m_emojiOnly)
        font.setPixelSize(int(emojiSizes[m_emojiOnly]));
    QList<QTextLayout::FormatRange> formats;
    formats.reserve(m_spans.size());
    for (const TextSpan &span : std::as_const(m_spans)) {
        QTextCharFormat format;
        if (span.styles & TextSpan::Bold)
            format.setFontWeight(QFont::DemiBold);
        if (span.styles & TextSpan::Italic)
            format.setFontItalic(true);
        if (span.styles & TextSpan::Strike)
            format.setFontStrikeOut(true);
        if (span.styles & TextSpan::Code)
            format.setFontFamilies({QFontDatabase::systemFont(QFontDatabase::FixedFont).family()});
        if (span.styles & (TextSpan::Link | TextSpan::Mention))
            format.setForeground(m_linkColor);
        formats.append({span.start, span.length, format});
    }

    QString text = m_text;
    text.replace(u'\n', QChar::LineSeparator);
    m_layout.clearLayout();
    m_layout.setFont(font);
    m_layout.setText(text);
    m_layout.setFormats(formats);
    QTextOption option;
    option.setWrapMode(QTextOption::WrapAtWordBoundaryOrAnywhere);
    option.setUseDesignMetrics(false);
    m_layout.setTextOption(option);
    breakLines();
}

void MessageText::breakLines()
{
    if (!isComponentComplete())
        return;
    const QFontMetricsF metrics(m_layout.font());
    const double height = lineHeightNow();
    const double baseline = std::round((height - metrics.ascent() - metrics.descent()) / 2 + metrics.ascent());
    m_widest = m_lastLine = 0;
    m_lines = 0;
    m_layout.beginLayout();
    for (QTextLine line = m_layout.createLine(); line.isValid(); line = m_layout.createLine()) {
        line.setLineWidth(qMax(1.0, m_maximumWidth));
        // Emoji and other fallback fonts are taller, the lines still keep the same distance
        line.setPosition({0, m_lines * height + baseline - line.ascent()});
        m_lastLine = line.naturalTextWidth();
        m_widest = qMax(m_widest, m_lastLine);
        ++m_lines;
    }
    m_layout.endLayout();
    m_dirty = true;
    resize();
    update();
}

void MessageText::resize()
{
    if (!isComponentComplete())
        return;
    double width = m_widest;
    double height = m_lines * lineHeightNow();
    if (m_metaWidth > 0) {
        if (m_lastLine + m_metaWidth <= m_maximumWidth) {
            width = qMax(width, m_lastLine + m_metaWidth);
        } else {
            width = qMax(width, m_metaWidth);
            height += m_lineHeight;
        }
    }
    setImplicitSize(std::ceil(width), height);
}

QSGNode *MessageText::updatePaintNode(QSGNode *old, UpdatePaintNodeData *)
{
    auto *node = static_cast<QSGTextNode *>(old);
    if (!node) {
        node = window()->createTextNode();
        node->setRenderType(QSGTextNode::NativeRendering);
        m_dirty = true;
    }
    if (m_dirty) {
        m_dirty = false;
        node->clear();
        node->setColor(m_color);
        node->setLinkColor(m_linkColor);
        node->addTextLayout({0, 0}, &m_layout);
    }
    return node;
}
