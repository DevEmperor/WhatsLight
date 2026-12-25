#pragma once

#include <QColor>
#include <QImage>
#include <QPointer>
#include <QQuickPaintedItem>
#include <QVariantList>
#include <qqmlregistration.h>

// A picture to draw on, turn and crop before it is sent. Every step is applied to the picture itself, undo starts from
// the original again.
class PictureEditor : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString path READ path WRITE setPath NOTIFY pathChanged)
    // "", "pen", "marker", "blur", "line", "arrow", "box" or "circle"
    Q_PROPERTY(QString tool MEMBER m_tool NOTIFY toolChanged)
    Q_PROPERTY(QColor ink MEMBER m_ink NOTIFY toolChanged)
    // Width of a line, compared with the shorter edge of the picture
    Q_PROPERTY(qreal thickness MEMBER m_thickness NOTIFY toolChanged)
    Q_PROPERTY(bool canUndo READ canUndo NOTIFY edited)
    Q_PROPERTY(bool canRedo READ canRedo NOTIFY edited)
    // Where the picture lies in this item
    Q_PROPERTY(QRectF area READ area NOTIFY areaChanged)
    Q_PROPERTY(bool ready READ ready NOTIFY pathChanged)

public:
    explicit PictureEditor(QQuickItem *parent = nullptr);

    QString path() const { return m_path; }
    void setPath(const QString &path);
    bool canUndo() const { return !m_steps.isEmpty(); }
    bool canRedo() const { return !m_undone.isEmpty(); }
    QRectF area() const;
    bool ready() const { return !m_picture.isNull(); }

    // A quarter to the right
    Q_INVOKABLE void turn();
    Q_INVOKABLE void mirror();
    // rect in this item
    Q_INVOKABLE void crop(const QRectF &rect);
    // Puts text or an emoji with its top left corner at a place of this item. height in this item.
    Q_INVOKABLE void write(const QString &text, const QPointF &at, qreal height);
    Q_INVOKABLE void undo();
    Q_INVOKABLE void redo();
    // The changed picture as a new file, or the old path if nothing changed
    Q_INVOKABLE QString save(bool transparent = false);

    void paint(QPainter *painter) override;

Q_SIGNALS:
    void pathChanged();
    void toolChanged();
    void edited();
    void areaChanged();

protected:
    void mousePressEvent(QMouseEvent *event) override;
    void mouseMoveEvent(QMouseEvent *event) override;
    void mouseReleaseEvent(QMouseEvent *event) override;
    void geometryChange(const QRectF &now, const QRectF &before) override;

private:
    struct Step {
        QString what;         // a tool, "turn", "mirror", "crop" or "text"
        QPolygonF points;     // in the picture as it was before this step
        QColor color;
        qreal width = 0;
        QString text;
    };
    void add(const Step &step);
    static void apply(QImage &picture, const Step &step);
    static void draw(QPainter &painter, const QImage &picture, const Step &step);
    QPointF toPicture(const QPointF &point) const;
    void changed();

    QString m_path;
    QString m_tool;
    QColor m_ink = Qt::red;
    qreal m_thickness = 0.012;
    QImage m_original;
    QImage m_picture;
    QList<Step> m_steps;
    QList<Step> m_undone;
    Step m_current;
    bool m_drawing = false;
};
