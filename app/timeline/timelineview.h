#pragma once

#include "glide.h"
#include "messagedata.h"
#include "rowheights.h"

#include <QElapsedTimer>
#include <QHash>
#include <QPointer>
#include <QQmlComponent>
#include <QQmlListProperty>
#include <QQuickItem>
#include <map>
#include <optional>

// Assigns a QML component to one kind of row
class TimelineDelegate : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_CLASSINFO("DefaultProperty", "component")
    Q_PROPERTY(MessageKind::Value kind MEMBER m_kind)
    Q_PROPERTY(QQmlComponent *component MEMBER m_component)

public:
    using QObject::QObject;
    MessageKind::Value m_kind = MessageKind::Text;
    QQmlComponent *m_component = nullptr;
};

// The message list. It only creates items for visible rows and reuses them.
//
// ListView guesses the heights of rows it has not shown, so scroll bar and jumps drift with bubbles of very
// different size. This view remembers which row is at the top (or that the end is shown) instead of a position in
// pixels. What the user reads stays in place, whatever is measured, loaded or inserted around it.
class TimelineView : public QQuickItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_CLASSINFO("DefaultProperty", "delegates")
    Q_PROPERTY(TimelineSource *source READ source WRITE setSource NOTIFY sourceChanged)
    Q_PROPERTY(QQmlListProperty<TimelineDelegate> delegates READ delegates CONSTANT)
    Q_PROPERTY(qreal topMargin READ topMargin WRITE setTopMargin NOTIFY marginsChanged)
    Q_PROPERTY(qreal bottomMargin READ bottomMargin WRITE setBottomMargin NOTIFY marginsChanged)
    Q_PROPERTY(qreal cacheHeight MEMBER m_cacheHeight)
    // At the end of a chat a new message pushes the others up instead of making them jump, and so does what opens below
    Q_PROPERTY(bool lively MEMBER m_lively)
    Q_PROPERTY(bool atEnd READ atEnd NOTIFY atEndChanged)
    Q_PROPERTY(bool moving READ moving NOTIFY movingChanged)
    Q_PROPERTY(int firstVisibleRow READ firstVisibleRow NOTIFY scrolled)
    Q_PROPERTY(QString dayLabel READ dayLabel NOTIFY dayLabelChanged)
    // Whether the chip of a day is where the floating one would be
    Q_PROPERTY(bool dayAtTop READ dayAtTop NOTIFY scrolled)
    // For the scroll bar, both between 0 and 1
    Q_PROPERTY(qreal visiblePosition READ visiblePosition NOTIFY scrolled)
    Q_PROPERTY(qreal visibleSize READ visibleSize NOTIFY scrolled)
    // Of all rows. Only right once each of them was shown
    Q_PROPERTY(qreal contentHeight READ contentHeight NOTIFY scrolled)

public:
    explicit TimelineView(QQuickItem *parent = nullptr);
    ~TimelineView() override;

    TimelineSource *source() const { return m_source; }
    void setSource(TimelineSource *source);
    QQmlListProperty<TimelineDelegate> delegates() { return {this, &m_delegates}; }
    qreal topMargin() const { return m_topMargin; }
    void setTopMargin(qreal margin);
    qreal bottomMargin() const { return m_bottomMargin; }
    void setBottomMargin(qreal margin);

    bool atEnd() const { return m_atEnd; }
    bool moving() const { return m_moving; }
    int firstVisibleRow() const { return m_firstVisible; }
    QString dayLabel() const { return m_dayLabel; }
    bool dayAtTop() const { return m_dayAtTop; }
    qreal visiblePosition() const;
    qreal visibleSize() const;
    qreal contentHeight() const { return m_topMargin + m_heights.total() + m_bottomMargin; }

    Q_INVOKABLE void scrollBy(qreal pixels);
    Q_INVOKABLE void scrollSmoothlyBy(qreal pixels);
    Q_INVOKABLE void scrollToFraction(qreal position);
    Q_INVOKABLE void showEnd();
    // Brings a row to the middle, however far away it is
    Q_INVOKABLE void showRow(int row);
    Q_INVOKABLE QQuickItem *itemAtRow(int row) const;

    struct Statistics {
        int created = 0;
        int reused = 0;
        int live = 0;
        int pooled = 0;
        double slowestLayout = 0; // milliseconds
        double layoutTime = 0;
        int layouts = 0;
    };
    Statistics statistics() const;
    void resetStatistics();

Q_SIGNALS:
    void sourceChanged();
    void marginsChanged();
    void atEndChanged();
    void movingChanged();
    void dayLabelChanged();
    void scrolled();
    // Rows at the beginning come into view, time to load older messages
    void startReached();

protected:
    void componentComplete() override;
    void geometryChange(const QRectF &newGeometry, const QRectF &oldGeometry) override;
    void itemChange(ItemChange change, const ItemChangeData &data) override;
    void updatePolish() override;
    void wheelEvent(QWheelEvent *event) override;

private:
    struct Entry {
        QQuickItem *item = nullptr;
        MessageData *data = nullptr;
        MessageKind::Value kind = MessageKind::Text;
    };

    double maximumTop() const;
    double currentTop() const;
    void setTop(double top);
    void layout();
    bool realize(int row);
    bool measure(int row);
    void release(Entry entry);
    void releaseAll();
    void place(double top);
    float estimate(int row) const;
    void estimateAll();
    void animate();
    void follow(double before);
    double late() const;
    void setMoving(bool moving);
    void nextFrame();
    void onRowsInserted(int first, int count);
    void onRowsRemoved(int first, int count);
    void onRowChanged(int row);
    void onReset();

    QPointer<TimelineSource> m_source;
    QList<TimelineDelegate *> m_delegates;
    std::map<int, Entry> m_live; // by row
    QHash<int, QList<Entry>> m_pool;
    RowHeights m_heights;

    // Where the user is: at the end, or this row with this many pixels of it above the upper edge
    bool m_atEnd = true;
    int m_anchorRow = 0;
    double m_anchorOffset = 0;
    int m_centerRow = -1;

    qreal m_topMargin = 0;
    qreal m_bottomMargin = 0;
    qreal m_cacheHeight = 600;
    qreal m_estimatedWidth = 0;
    int m_firstVisible = -1;
    QString m_dayLabel;
    bool m_dayAtTop = false;

    // So many pixels lay between where the rows are to be and where they were, when it began
    bool m_lively = false;
    double m_late = 0;
    QElapsedTimer m_lateSince;
    std::optional<double> m_before; // the top before the change that the next layout deals with
    int m_windowHeight = 0;

    Glide m_glide;
    bool m_moving = false;
    bool m_inLayout = false;
    bool m_resized = false; // a row on screen has another height than before
    bool m_unfinished = false;
    Statistics m_statistics;
};
