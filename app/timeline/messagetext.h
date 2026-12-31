#pragma once

#include "messagedata.h"

#include <QColor>
#include <QFont>
#include <QQuickItem>
#include <QSGTextNode>
#include <QTextLayout>

// Text of a message with bold, italic, links and so on. It has a fixed line height and leaves room for the time
// behind the last word, or adds a line if the time does not fit. Text can be selected with the mouse, in one message
// at a time.
class MessageText : public QQuickItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(MessageData *message READ message WRITE setMessage NOTIFY messageChanged)
    Q_PROPERTY(QFont font READ font WRITE setFont NOTIFY fontChanged)
    Q_PROPERTY(qreal lineHeight READ lineHeight WRITE setLineHeight NOTIFY fontChanged)
    Q_PROPERTY(qreal maximumWidth READ maximumWidth WRITE setMaximumWidth NOTIFY maximumWidthChanged)
    Q_PROPERTY(qreal metaWidth READ metaWidth WRITE setMetaWidth NOTIFY metaWidthChanged)
    Q_PROPERTY(QColor color READ color WRITE setColor NOTIFY colorsChanged)
    Q_PROPERTY(QColor linkColor READ linkColor WRITE setLinkColor NOTIFY colorsChanged)
    Q_PROPERTY(QColor selectionColor READ selectionColor WRITE setSelectionColor NOTIFY colorsChanged)
    // As for Text, with the same numbers
    Q_PROPERTY(int renderType READ renderType WRITE setRenderType NOTIFY renderTypeChanged)

public:
    explicit MessageText(QQuickItem *parent = nullptr);

    MessageData *message() const { return m_message; }
    void setMessage(MessageData *message);
    QFont font() const { return m_font; }
    void setFont(const QFont &font);
    qreal lineHeight() const { return m_lineHeight; }
    void setLineHeight(qreal height);
    qreal maximumWidth() const { return m_maximumWidth; }
    void setMaximumWidth(qreal width);
    qreal metaWidth() const { return m_metaWidth; }
    void setMetaWidth(qreal width);
    QColor color() const { return m_color; }
    void setColor(const QColor &color);
    QColor linkColor() const { return m_linkColor; }
    void setLinkColor(const QColor &color);
    QColor selectionColor() const { return m_selectionColor; }
    void setSelectionColor(const QColor &color);
    int renderType() const { return m_renderType; }
    void setRenderType(int type);

    // The address of the link at this point, empty if there is none
    Q_INVOKABLE QString linkAt(qreal x, qreal y) const;

    // The text selected in any message
    static QString selectedText();
    static void clearSelection();

Q_SIGNALS:
    void messageChanged();
    void fontChanged();
    void maximumWidthChanged();
    void metaWidthChanged();
    void colorsChanged();
    void renderTypeChanged();
    void linkActivated(const QString &link, QPointF at);

protected:
    void componentComplete() override;
    QSGNode *updatePaintNode(QSGNode *old, UpdatePaintNodeData *) override;
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;
    void mouseDoubleClickEvent(QMouseEvent *event) override;
    void hoverMoveEvent(QHoverEvent *event) override;

private:
    void shape();      // new text, font or colours
    void breakLines(); // new width
    void resize();     // new width of the time
    void select(int from, int to);
    int positionAt(QPointF point) const;
    double lineHeightNow() const;

    QPointer<MessageData> m_message;
    QFont m_font;
    QTextLayout m_layout;
    QString m_text;
    QList<TextSpan> m_spans;
    int m_emojiOnly = 0;
    qreal m_lineHeight = 20;
    qreal m_maximumWidth = 400;
    qreal m_metaWidth = 0;
    double m_widest = 0;
    double m_lastLine = 0;
    int m_lines = 0;
    int m_selectionStart = 0;
    int m_selectionEnd = 0;
    int m_pressed = -1;
    QPointF m_pressPoint;
    QColor m_color = Qt::black;
    QColor m_linkColor = Qt::darkGreen;
    QColor m_selectionColor = QColor(0, 120, 215, 90);
    int m_renderType = QSGTextNode::NativeRendering;
    bool m_dirty = true;
};
