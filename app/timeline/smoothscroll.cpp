#include "smoothscroll.h"

#include <QQuickWindow>
#include <QWheelEvent>
#include <cmath>

void SmoothScroll::setTarget(QQuickItem *target)
{
    if (target == m_target)
        return;
    if (m_target) {
        m_target->removeEventFilter(this);
        m_target->disconnect(this);
    }
    m_target = target;
    m_glide.stop();
    if (target) {
        target->installEventFilter(this);
        connect(target, &QQuickItem::windowChanged, this, &SmoothScroll::follow);
    }
    follow(target ? target->window() : nullptr);
    Q_EMIT targetChanged();
}

void SmoothScroll::follow(QQuickWindow *window)
{
    disconnect(m_frames);
    if (window)
        m_frames = connect(window, &QQuickWindow::afterAnimating, this, &SmoothScroll::frame);
}

double SmoothScroll::number(const char *name) const
{
    return m_target->property(name).toDouble();
}

bool SmoothScroll::sideways() const
{
    return number("contentWidth") > m_target->width() + 1 && number("contentHeight") <= m_target->height() + 1;
}

SmoothScroll::Range SmoothScroll::range(bool sideways) const
{
    const double first = sideways ? number("originX") - number("leftMargin") : number("originY") - number("topMargin");
    const double last = sideways ? number("originX") + number("contentWidth") + number("rightMargin") - m_target->width()
                                 : number("originY") + number("contentHeight") + number("bottomMargin") - m_target->height();
    return {first, qMax(first, last)};
}

bool SmoothScroll::eventFilter(QObject *object, QEvent *event)
{
    if (event->type() != QEvent::Wheel || object != m_target)
        return QObject::eventFilter(object, event);
    auto *wheel = static_cast<QWheelEvent *>(event);
    const bool across = sideways();
    // A page that is also too wide goes sideways under the fingers as it always did
    const QPoint fingers = wheel->pixelDelta();
    if (!across && qAbs(fingers.x()) > qAbs(fingers.y()) && number("contentWidth") > m_target->width() + 1)
        return false;
    wheel->ignore();
    const Range all = range(across);
    // With Ctrl it is for the size of the text, and a page that fits leaves it to the one around it
    if (wheel->modifiers() & Qt::ControlModifier || all.last - all.first < 1 || (m_inside && m_glide.heldElsewhere()))
        return true;
    const double at = number(across ? "contentX" : "contentY");
    if (!m_glide.moving()) {
        const QPoint way = wheel->pixelDelta().isNull() ? wheel->angleDelta() : wheel->pixelDelta();
        const int along = across && qAbs(way.x()) > qAbs(way.y()) ? way.x() : way.y();
        if ((along > 0 && at <= all.first + 0.5) || (along < 0 && at >= all.last - 0.5)) {
            // Whoever got to the end of a small area with a swing does not want the page to jump
            wheel->setAccepted(m_inside && m_glide.held());
            return true;
        }
    }
    if (m_glide.take(*wheel, across)) {
        wheel->accept();
        start();
    }
    return true;
}

void SmoothScroll::by(qreal pixels)
{
    if (!m_target)
        return;
    m_glide.push(pixels);
    start();
}

void SmoothScroll::start()
{
    const double now = number(sideways() ? "contentX" : "contentY");
    if (now != m_written)
        m_at = m_written = now;
    if (m_target->window())
        m_target->window()->update();
}

void SmoothScroll::frame()
{
    if (!m_glide.moving() || !m_target)
        return;
    const bool across = sideways();
    const char *name = across ? "contentX" : "contentY";
    // Somebody took the scroll bar, or the list went to a row
    if (std::abs(number(name) - m_written) > 1) {
        m_glide.stop();
        return;
    }
    const Range all = range(across);
    m_at += m_glide.next(m_target->window());
    if (m_at <= all.first || m_at >= all.last) {
        m_at = qBound(all.first, m_at, all.last);
        // Lists only guess their length and find out when they come close
        if (all.first == m_range.first && all.last == m_range.last)
            m_glide.stop();
    }
    m_range = all;
    // Text is only sharp on whole pixels of the screen
    const double pixel = m_target->window()->effectiveDevicePixelRatio();
    m_written = std::round(m_at * pixel) / pixel;
    m_target->setProperty(name, m_written);
    m_written = number(name);
    m_target->window()->update();
}
