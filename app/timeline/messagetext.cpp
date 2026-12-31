#include "messagetext.h"

#include <QFontDatabase>
#include <QFontMetricsF>
#include <QQuickWindow>
#include <QSGRectangleNode>
#include <QSGTextNode>
#include <cmath>

namespace {
// Messages of up to three emoji are shown larger
constexpr double emojiSizes[] = {0, 42, 36, 30};
constexpr double quoteIndent = 12;

QPointer<MessageText> selected; // the only text with a selection
} // namespace

MessageText::MessageText(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemHasContents);
    setAcceptedMouseButtons(Qt::LeftButton);
    setAcceptHoverEvents(true);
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

void MessageText::setSelectionColor(const QColor &color)
{
    if (m_selectionColor == color)
        return;
    m_selectionColor = color;
    m_dirty = true;
    update();
    Q_EMIT colorsChanged();
}

void MessageText::setRenderType(int type)
{
    if (m_renderType == type)
        return;
    m_renderType = type;
    m_dirty = true;
    update();
    Q_EMIT renderTypeChanged();
}

QString MessageText::linkAt(qreal x, qreal y) const
{
    const int index = int(std::floor(y / lineHeightNow()));
    if (index < 0 || index >= m_layout.lineCount())
        return {};
    const QTextLine line = m_layout.lineAt(index);
    if (x < line.x() || x > line.x() + line.naturalTextWidth())
        return {};
    const int position = line.xToCursor(x, QTextLine::CursorOnCharacter);
    for (const TextSpan &span : m_spans) {
        if (!span.link.isEmpty() && position >= span.start && position < span.start + span.length)
            return span.link;
    }
    return {};
}

int MessageText::positionAt(QPointF point) const
{
    if (!m_layout.lineCount())
        return 0;
    const int index = qBound(0, int(std::floor(point.y() / lineHeightNow())), m_layout.lineCount() - 1);
    return m_layout.lineAt(index).xToCursor(point.x());
}

QString MessageText::selectedText()
{
    if (!selected || selected->m_selectionStart == selected->m_selectionEnd)
        return {};
    const int from = qMin(selected->m_selectionStart, selected->m_selectionEnd);
    const int to = qMax(selected->m_selectionStart, selected->m_selectionEnd);
    return selected->m_text.mid(from, to - from);
}

void MessageText::clearSelection()
{
    if (selected)
        selected->select(0, 0);
}

void MessageText::select(int from, int to)
{
    if (from != to && selected != this) {
        clearSelection();
        selected = this;
    } else if (from == to && selected == this) {
        selected = nullptr;
    }
    if (m_selectionStart == from && m_selectionEnd == to)
        return;
    m_selectionStart = from;
    m_selectionEnd = to;
    m_dirty = true;
    update();
}

void MessageText::mousePressEvent(QMouseEvent *event)
{
    clearSelection();
    m_pressPoint = event->position();
    m_pressed = positionAt(m_pressPoint);
}

void MessageText::mouseMoveEvent(QMouseEvent *event)
{
    if (m_pressed < 0)
        return;
    if ((event->position() - m_pressPoint).manhattanLength() > 4 || selected == this) {
        setKeepMouseGrab(true);
        select(m_pressed, positionAt(event->position()));
    }
}

void MessageText::mouseReleaseEvent(QMouseEvent *event)
{
    m_pressed = -1;
    setKeepMouseGrab(false);
    if (selected == this)
        return;
    if (const QString link = linkAt(event->position().x(), event->position().y()); !link.isEmpty())
        Q_EMIT linkActivated(link, event->position());
}

void MessageText::mouseDoubleClickEvent(QMouseEvent *event)
{
    const int position = positionAt(event->position());
    int from = position;
    int to = position;
    while (from > 0 && m_text[from - 1].isLetterOrNumber())
        --from;
    while (to < m_text.size() && m_text[to].isLetterOrNumber())
        ++to;
    select(from, to);
}

void MessageText::hoverMoveEvent(QHoverEvent *event)
{
    const bool link = !linkAt(event->position().x(), event->position().y()).isEmpty();
    setCursor(link ? Qt::PointingHandCursor : Qt::IBeamCursor);
    // The pointer is still over the bubble, which shows its buttons
    event->ignore();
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
    select(0, 0);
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
        const bool quoted = std::ranges::any_of(m_spans, [start = line.textStart()](const TextSpan &span) {
            return (span.styles & TextSpan::Quote) && start >= span.start && start < span.start + span.length;
        });
        const double indent = quoted ? quoteIndent : 0;
        line.setLineWidth(qMax(1.0, m_maximumWidth - indent));
        // Emoji and other fallback fonts are taller, the lines still keep the same distance
        line.setPosition({indent, m_lines * height + baseline - line.ascent()});
        m_lastLine = indent + line.naturalTextWidth();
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
    // The boxes come first, so they are behind the text
    QSGNode *root = old;
    if (!root) {
        root = new QSGNode;
        root->appendChildNode(window()->createTextNode());
        m_dirty = true;
    }
    if (!m_dirty)
        return root;
    m_dirty = false;
    auto *text = static_cast<QSGTextNode *>(root->lastChild());
    while (root->firstChild() != text) {
        QSGNode *box = root->firstChild();
        root->removeChildNode(box);
        delete box;
    }
    const auto box = [&](const QRectF &rect, const QColor &color) {
        QSGRectangleNode *node = window()->createRectangleNode();
        node->setRect(rect);
        node->setColor(color);
        root->insertChildNodeBefore(node, text);
    };
    const double height = lineHeightNow();
    const int from = qMin(m_selectionStart, m_selectionEnd);
    const int to = qMax(m_selectionStart, m_selectionEnd);
    for (int i = 0; i < m_layout.lineCount(); ++i) {
        const QTextLine line = m_layout.lineAt(i);
        if (line.x() > 0) {
            QColor bar = m_color;
            bar.setAlphaF(0.35f);
            box({0, i * height, 3, height}, bar);
        }
        const int start = qMax(from, line.textStart());
        const int end = qMin(to, line.textStart() + line.textLength());
        if (start < end) {
            const double left = line.cursorToX(start);
            box({left, i * height, qMax(4.0, line.cursorToX(end) - left), height}, m_selectionColor);
        }
    }
    text->clear();
    text->setRenderType(QSGTextNode::RenderType(m_renderType));
    text->setColor(m_color);
    text->setLinkColor(m_linkColor);
    text->addTextLayout({0, 0}, &m_layout);
    return root;
}
