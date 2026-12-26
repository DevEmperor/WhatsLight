#include "timelineview.h"

#include <QQmlContext>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QWheelEvent>
#include <cmath>

namespace {
constexpr double wheelTime = 0.055;   // seconds until about two thirds of a wheel step are done
constexpr double swipeFriction = 4.2; // how fast a swipe runs out
constexpr double cacheBudget = 2.5;   // milliseconds per frame for rows that are not visible yet
constexpr int maximumPool = 40;       // unused items kept per kind, about one screen
} // namespace

TimelineView::TimelineView(QQuickItem *parent)
    : QQuickItem(parent)
{
    setFlag(ItemClipsChildrenToShape);
    setClip(true);
}

TimelineView::~TimelineView()
{
    for (auto &[row, entry] : m_live)
        entry.item->disconnect(this);
}

void TimelineView::setSource(TimelineSource *source)
{
    if (m_source == source)
        return;
    if (m_source)
        m_source->disconnect(this);
    m_source = source;
    if (m_source) {
        connect(m_source, &TimelineSource::rowsInserted, this, &TimelineView::onRowsInserted);
        connect(m_source, &TimelineSource::rowsRemoved, this, &TimelineView::onRowsRemoved);
        connect(m_source, &TimelineSource::rowChanged, this, &TimelineView::onRowChanged);
        connect(m_source, &TimelineSource::reset, this, &TimelineView::onReset);
    }
    onReset();
    Q_EMIT sourceChanged();
}

void TimelineView::setTopMargin(qreal margin)
{
    if (m_topMargin == margin)
        return;
    m_topMargin = margin;
    polish();
    Q_EMIT marginsChanged();
}

void TimelineView::setBottomMargin(qreal margin)
{
    if (m_bottomMargin == margin)
        return;
    m_bottomMargin = margin;
    polish();
    Q_EMIT marginsChanged();
}

qreal TimelineView::visiblePosition() const
{
    const double total = m_topMargin + m_heights.total() + m_bottomMargin;
    return total > height() ? currentTop() / total : 0;
}

qreal TimelineView::visibleSize() const
{
    const double total = m_topMargin + m_heights.total() + m_bottomMargin;
    return total > height() && total > 0 ? height() / total : 1;
}

double TimelineView::maximumTop() const
{
    return m_topMargin + m_heights.total() + m_bottomMargin - height();
}

double TimelineView::currentTop() const
{
    const double maximum = maximumTop();
    // A chat that does not fill the window sits at its lower edge
    if (m_atEnd || maximum <= 0)
        return maximum;
    double top = 0;
    if (m_centerRow >= 0)
        top = m_topMargin + m_heights.top(m_centerRow) + (m_heights.height(m_centerRow) - height()) / 2;
    else
        top = m_topMargin + m_heights.top(m_anchorRow) + m_anchorOffset;
    return qBound(0.0, top, maximum);
}

void TimelineView::setTop(double top)
{
    const double maximum = maximumTop();
    top = qBound(qMin(0.0, maximum), top, maximum);
    const bool atEnd = top >= maximum - 0.5;
    m_centerRow = -1;
    m_anchorRow = m_heights.rowAt(qMax(0.0, top - m_topMargin));
    m_anchorOffset = top - m_topMargin - (m_heights.count() ? m_heights.top(m_anchorRow) : 0);
    if (m_atEnd != atEnd) {
        m_atEnd = atEnd;
        Q_EMIT atEndChanged();
    }
}

void TimelineView::scrollBy(qreal pixels)
{
    if (!m_heights.count() || pixels == 0)
        return;
    setTop(currentTop() + pixels);
    polish();
}

void TimelineView::scrollSmoothlyBy(qreal pixels)
{
    m_velocity = 0;
    // Turning the wheel the other way must act at once
    if (m_pending * pixels < 0)
        m_pending = 0;
    m_pending += pixels;
    if (!m_moving)
        m_frameTimer.start();
    setMoving(true);
    polish();
}

void TimelineView::scrollToFraction(qreal position)
{
    m_pending = m_velocity = 0;
    setTop(position * (m_topMargin + m_heights.total() + m_bottomMargin));
    polish();
}

void TimelineView::showEnd()
{
    m_pending = m_velocity = 0;
    m_centerRow = -1;
    if (!m_atEnd) {
        m_atEnd = true;
        Q_EMIT atEndChanged();
    }
    polish();
}

void TimelineView::showRow(int row)
{
    if (!m_source || row < 0 || row >= m_source->count())
        return;
    m_pending = m_velocity = 0;
    m_centerRow = row;
    if (m_atEnd) {
        m_atEnd = false;
        Q_EMIT atEndChanged();
    }
    polish();
}

QQuickItem *TimelineView::itemAtRow(int row) const
{
    const auto found = m_live.find(row);
    return found == m_live.end() ? nullptr : found->second.item;
}

TimelineView::Statistics TimelineView::statistics() const
{
    Statistics result = m_statistics;
    result.live = int(m_live.size());
    for (const auto &entries : m_pool)
        result.pooled += int(entries.size());
    return result;
}

void TimelineView::resetStatistics()
{
    m_statistics = {};
}

void TimelineView::componentComplete()
{
    QQuickItem::componentComplete();
    polish();
}

void TimelineView::geometryChange(const QRectF &newGeometry, const QRectF &oldGeometry)
{
    QQuickItem::geometryChange(newGeometry, oldGeometry);
    polish();
}

void TimelineView::itemChange(ItemChange change, const ItemChangeData &data)
{
    QQuickItem::itemChange(change, data);
    if (change == ItemSceneChange && data.window) {
        // Movement goes on with the next frame, not with a timer
        connect(data.window, &QQuickWindow::afterAnimating, this, [this] {
            if (m_moving || m_unfinished)
                polish();
        });
    }
}

void TimelineView::updatePolish()
{
    if (!isComponentComplete() || width() <= 0 || height() <= 0)
        return;
    QElapsedTimer timer;
    timer.start();
    if (m_estimatedWidth != width())
        estimateAll();
    if (m_moving)
        animate();
    layout();
    const double elapsed = timer.nsecsElapsed() / 1e6;
    m_statistics.layoutTime += elapsed;
    m_statistics.slowestLayout = qMax(m_statistics.slowestLayout, elapsed);
    ++m_statistics.layouts;
}

void TimelineView::animate()
{
    const double seconds = qBound(0.001, m_frameTimer.nsecsElapsed() / 1e9, 0.05);
    m_frameTimer.start();
    double step = 0;
    if (m_pending != 0) {
        step = m_pending * (1 - std::exp(-seconds / wheelTime));
        // Finish in whole pixels instead of creeping towards the goal
        if (std::abs(m_pending) < 0.5)
            step = m_pending;
        m_pending -= step;
    } else if (m_velocity != 0) {
        step = m_velocity * seconds;
        m_velocity *= std::exp(-swipeFriction * seconds);
        if (std::abs(m_velocity) < 12)
            m_velocity = 0;
    }
    const double before = currentTop();
    setTop(before + step);
    if (std::abs(currentTop() - before) < 0.001 && std::abs(step) > 0.5)
        m_pending = m_velocity = 0; // reached one of the ends
    if (m_pending == 0 && m_velocity == 0)
        setMoving(false);
    nextFrame();
}

void TimelineView::layout()
{
    if (!m_source || !m_heights.count()) {
        releaseAll();
        return;
    }
    m_inLayout = true;
    m_unfinished = false;
    if (std::exchange(m_resized, false)) {
        for (const auto &[row, entry] : m_live)
            measure(row);
    }

    // After a jump none of the old rows is needed, so the new ones can use their items at once
    double top = currentTop();
    int first = m_heights.rowAt(top - m_topMargin);
    int last = m_heights.rowAt(top - m_topMargin + height());
    if (!m_live.empty() && (m_live.rbegin()->first < first || m_live.begin()->first > last))
        releaseAll();

    // Showing a row reveals its real height, which may bring other rows into view. After a few rounds nothing changes.
    for (int round = 0; round < 20; ++round) {
        top = currentTop();
        first = m_heights.rowAt(top - m_topMargin);
        last = m_heights.rowAt(top - m_topMargin + height());
        bool changed = false;
        for (int row = first; row <= last; ++row)
            changed |= realize(row);
        if (!changed)
            break;
    }

    // Rows just outside follow, a few per frame, so that fast scrolling stays smooth
    QElapsedTimer budget;
    budget.start();
    const double from = top - m_topMargin - m_cacheHeight;
    const double to = top - m_topMargin + height() + m_cacheHeight;
    int before = first;
    int after = last;
    while (before > 0 && m_heights.top(before) > from)
        --before;
    while (after < m_heights.count() - 1 && m_heights.top(after + 1) < to)
        ++after;
    for (auto it = m_live.begin(); it != m_live.end();) {
        if (it->first < before || it->first > after) {
            const Entry entry = it->second;
            it = m_live.erase(it);
            release(entry);
        } else {
            ++it;
        }
    }
    for (int distance = 1; first - distance >= before || last + distance <= after; ++distance) {
        for (const int row : {first - distance, last + distance}) {
            if (row < before || row > after || m_live.contains(row))
                continue;
            if (budget.nsecsElapsed() > cacheBudget * 1e6) {
                m_unfinished = true;
                break;
            }
            realize(row);
        }
        if (m_unfinished)
            break;
    }

    top = currentTop();
    place(top);
    m_inLayout = false;
    if (m_unfinished)
        nextFrame();

    // From here on the position is tied to the first visible row
    if (!m_atEnd)
        setTop(top);
    const int visible = m_heights.rowAt(top - m_topMargin);
    if (visible != m_firstVisible) {
        m_firstVisible = visible;
        const QString label = m_source->dayLabel(visible);
        if (label != m_dayLabel) {
            m_dayLabel = label;
            Q_EMIT dayLabelChanged();
        }
    }
    m_dayAtTop = false;
    for (int row = visible; row < m_heights.count(); ++row) {
        const double y = m_heights.top(row) + m_topMargin - top;
        if (y > 44)
            break;
        m_dayAtTop |= m_source->at(row).kind == MessageKind::Day;
    }
    Q_EMIT scrolled();
    if (top < height())
        Q_EMIT startReached();
}

bool TimelineView::realize(int row)
{
    if (m_live.contains(row))
        return false;
    const MessageKind::Value kind = m_source->at(row).kind;
    Entry entry;
    if (auto &pool = m_pool[kind]; !pool.isEmpty()) {
        entry = pool.takeLast();
        entry.data->bind(m_source, row);
        ++m_statistics.reused;
    } else {
        const auto delegate =
            std::ranges::find_if(m_delegates, [kind](const TimelineDelegate *d) { return d->m_kind == kind; });
        if (delegate == m_delegates.end() || !(*delegate)->m_component)
            return m_heights.measure(row, 0);
        QQmlComponent *component = (*delegate)->m_component;
        entry.kind = kind;
        entry.data = new MessageData;
        entry.data->bind(m_source, row);
        QQmlContext *context = component->creationContext() ? component->creationContext() : qmlContext(this);
        QObject *object = component->beginCreate(context);
        entry.item = qobject_cast<QQuickItem *>(object);
        if (!entry.item) {
            qWarning() << "Message delegate failed:" << component->errorString();
            delete object;
            delete entry.data;
            return m_heights.measure(row, 0);
        }
        entry.data->setParent(entry.item);
        QQmlEngine::setObjectOwnership(entry.item, QQmlEngine::CppOwnership);
        entry.item->setParent(this);
        entry.item->setParentItem(this);
        entry.item->setWidth(width());
        component->setInitialProperties(entry.item, {{QStringLiteral("message"), QVariant::fromValue(entry.data)}});
        component->completeCreate();
        ++m_statistics.created;
    }
    entry.item->setWidth(width());
    entry.item->setVisible(true);
    // A message can change while it is shown, for example when a reaction arrives, or get narrower beside its box when
    // several messages are chosen
    connect(entry.item, &QQuickItem::implicitHeightChanged, this, [this] {
        if (m_inLayout)
            return;
        m_resized = true;
        polish();
    });
    m_live.emplace(row, entry);
    return measure(row);
}

bool TimelineView::measure(int row)
{
    const QQuickItem *item = m_live.at(row).item;
    return m_heights.measure(row, std::ceil(item->implicitHeight()));
}

void TimelineView::release(Entry entry)
{
    entry.item->disconnect(this);
    auto &pool = m_pool[entry.kind];
    if (pool.size() >= maximumPool) {
        entry.item->setParentItem(nullptr);
        entry.item->deleteLater();
        return;
    }
    entry.item->setVisible(false);
    pool.append(entry);
}

void TimelineView::releaseAll()
{
    for (const auto &[row, entry] : std::exchange(m_live, {}))
        release(entry);
}

void TimelineView::place(double top)
{
    // Text is only sharp on whole pixels of the screen
    const double scale = window() ? window()->effectiveDevicePixelRatio() : 1;
    double y = 0;
    int previous = -2;
    for (auto &[row, entry] : m_live) {
        if (row != previous + 1)
            y = m_heights.top(row);
        previous = row;
        entry.item->setPosition({0, std::round((m_topMargin + y - top) * scale) / scale});
        y += m_heights.height(row);
    }
}

float TimelineView::estimate(int row) const
{
    // Rough numbers for the scroll bar. They are replaced as soon as the row is shown.
    const Message &message = m_source->at(row);
    const double textWidth = qMax(120.0, width() * 0.82 * 0.65 - 16);
    switch (message.kind) {
    case MessageKind::Day:
    case MessageKind::Unread:
        return 39;
    case MessageKind::Notice:
        return 39;
    case MessageKind::Encryption:
        return 58;
    case MessageKind::Typing:
        return 46;
    default:
        break;
    }
    double height = message.lastInGroup ? 12 : 2;
    if (message.showAuthor)
        height += 22;
    if (message.forwarded)
        height += 20;
    if (!message.quoteText.isEmpty())
        height += 54;
    if (message.reactionCount)
        height += 22;
    const auto textHeight = [&](double available) {
        const double lines = std::ceil(message.text.size() * 6.9 / available) + message.text.count(u'\n');
        return message.emojiOnly ? 42.0 : 20 * qMax(1.0, lines);
    };
    switch (message.kind) {
    case MessageKind::Image:
    case MessageKind::Video:
    case MessageKind::Gif: {
        const double imageWidth = message.mediaHeight > message.mediaWidth ? 240 : qMin(330.0, width() * 0.6);
        height += 6 + (message.mediaWidth ? qMin(338.0, imageWidth * message.mediaHeight / message.mediaWidth) : 240);
        if (!message.text.isEmpty())
            height += textHeight(imageWidth) + 10;
        break;
    }
    case MessageKind::Voice:
    case MessageKind::Audio:
        height += 67;
        break;
    case MessageKind::Album:
        height += message.extra.value(QStringLiteral("items")).toList().size() > 2 ? 336 : 170;
        break;
    case MessageKind::VideoNote:
        height += 220;
        break;
    case MessageKind::Sticker:
        height += 180;
        break;
    case MessageKind::Document:
        height += message.thumbnail.isEmpty() ? 87 : 87 + 118;
        break;
    case MessageKind::Location:
        height += 180;
        break;
    case MessageKind::Contact:
        height += 116;
        break;
    case MessageKind::Poll:
        height += 100 + 44 * message.extra.value(QStringLiteral("options")).toList().size();
        break;
    case MessageKind::Call:
        height += 66;
        break;
    case MessageKind::StickerPack:
        height += 116;
        break;
    default:
        height += textHeight(textWidth) + 14;
    }
    return float(height);
}

void TimelineView::estimateAll()
{
    // Keep the row the user reads, its position in pixels changes with the new width
    const int row = m_centerRow >= 0 ? m_centerRow : m_anchorRow;
    const double part = m_heights.count() ? m_anchorOffset / qMax(1.0, m_heights.height(row)) : 0;
    m_estimatedWidth = width();
    QList<float> heights;
    const int count = m_source ? m_source->count() : 0;
    heights.reserve(count);
    for (int i = 0; i < count; ++i)
        heights.append(estimate(i));
    m_heights.assign(std::move(heights));

    m_inLayout = true;
    for (const auto &[liveRow, entry] : m_live) {
        entry.item->setWidth(width());
        measure(liveRow);
    }
    m_inLayout = false;
    if (count && !m_atEnd && m_centerRow < 0)
        m_anchorOffset = part * m_heights.height(m_anchorRow);
}

void TimelineView::setMoving(bool moving)
{
    if (m_moving == moving)
        return;
    m_moving = moving;
    Q_EMIT movingChanged();
}

void TimelineView::nextFrame()
{
    if (window())
        window()->update();
}

void TimelineView::wheelEvent(QWheelEvent *event)
{
    if (event->modifiers() & Qt::ControlModifier) {
        event->ignore();
        return;
    }
    event->accept();
    if (event->phase() == Qt::ScrollEnd) {
        // The desktop reports the end of a swipe but not its momentum
        if (m_swipeTimer.isValid() && m_swipeTimer.elapsed() < 60 && std::abs(m_velocity) > 150) {
            m_frameTimer.start();
            setMoving(true);
            polish();
        } else if (!m_moving) {
            m_velocity = 0;
        }
        return;
    }
    if (!event->pixelDelta().isNull()) {
        const double pixels = -event->pixelDelta().y();
        const double seconds = m_swipeTimer.isValid() ? m_swipeTimer.nsecsElapsed() / 1e9 : 1;
        m_swipeTimer.start();
        m_pending = 0;
        setMoving(false);
        m_velocity = seconds > 0.1 ? 0 : 0.7 * m_velocity + 0.3 * pixels / qMax(0.004, seconds);
        scrollBy(pixels);
    } else if (event->angleDelta().y()) {
        scrollSmoothlyBy(-event->angleDelta().y() / 120.0 * m_wheelStep);
    }
}

void TimelineView::onRowsInserted(int first, int count)
{
    // Older messages of the same day go in below its date. The messages on screen are to stay where they are, not
    // the date above them.
    if (m_anchorRow < first && first < m_heights.count()) {
        int row = m_anchorRow;
        while (row < first && (m_source->at(row).kind == MessageKind::Day || m_source->at(row).kind == MessageKind::Encryption))
            ++row;
        if (row == first) {
            m_anchorOffset -= m_heights.top(first) - m_heights.top(m_anchorRow);
            m_anchorRow = first;
        }
    }

    QList<float> heights;
    heights.reserve(count);
    for (int row = first; row < first + count; ++row)
        heights.append(estimate(row));
    m_heights.insert(first, heights);

    std::map<int, Entry> moved;
    for (const auto &[row, entry] : m_live) {
        const int now = row >= first ? row + count : row;
        entry.data->moveTo(now);
        moved.emplace(now, entry);
    }
    m_live = std::move(moved);
    if (m_anchorRow >= first)
        m_anchorRow += count;
    if (m_centerRow >= first)
        m_centerRow += count;
    m_firstVisible = -1;
    polish();
}

void TimelineView::onRowsRemoved(int first, int count)
{
    m_heights.remove(first, count);
    std::map<int, Entry> kept;
    for (const auto &[row, entry] : m_live) {
        if (row >= first && row < first + count) {
            release(entry);
            continue;
        }
        const int now = row >= first ? row - count : row;
        entry.data->moveTo(now);
        kept.emplace(now, entry);
    }
    m_live = std::move(kept);
    if (m_anchorRow >= first + count) {
        m_anchorRow -= count;
    } else if (m_anchorRow >= first) {
        m_anchorRow = qBound(0, first, qMax(0, m_heights.count() - 1));
        m_anchorOffset = 0;
    }
    m_centerRow = -1;
    m_firstVisible = -1;
    polish();
}

void TimelineView::onRowChanged(int row)
{
    const auto found = m_live.find(row);
    if (found == m_live.end()) {
        m_heights.measure(row, estimate(row));
        m_heights.forget(row);
    } else if (m_source->at(row).kind != found->second.kind) {
        const Entry entry = found->second;
        m_live.erase(found);
        release(entry);
    } else {
        m_inLayout = true;
        found->second.data->bind(m_source, row);
        measure(row);
        m_inLayout = false;
    }
    polish();
}

void TimelineView::onReset()
{
    releaseAll();
    m_pending = m_velocity = 0;
    m_anchorRow = 0;
    m_anchorOffset = 0;
    m_centerRow = -1;
    m_firstVisible = -1;
    // There is always a height for every row, better estimates follow once the width is known
    m_heights.assign(QList<float>(m_source ? m_source->count() : 0, 40));
    m_estimatedWidth = -1;
    if (!m_atEnd) {
        m_atEnd = true;
        Q_EMIT atEndChanged();
    }
    polish();
}
