#include "glide.h"

#include <QQuickWindow>
#include <QScreen>
#include <QWheelEvent>
#include <cmath>

namespace {
constexpr double notch = 200;        // pixels for one step of a wheel
constexpr double fingerWay = 3;      // the desktop reports the bare way of the fingers, browsers go this much further
constexpr double wheelPull = 15;     // a step is over after about a third of a second
constexpr double fingerPull = 38;    // close behind the fingers
constexpr double coastPull = 5.5;    // after a swipe, about a second
constexpr double coastTime = 0.3;    // seconds a swipe would go on at its speed
constexpr double slowestSwipe = 150; // pixels per second, below it the page stays where it is
} // namespace

bool Glide::take(const QWheelEvent &event, bool sideways)
{
    if (event.phase() == Qt::ScrollEnd) {
        const bool ours = m_finger;
        if (m_finger)
            letGo(event.timestamp());
        return ours;
    }
    if (const QPoint way = event.pixelDelta(); !way.isNull()) {
        const int along = sideways ? way.x() : way.y();
        if (std::abs(along) <= std::abs(sideways ? way.y() : way.x()))
            return false;
        const double pixels = -along * fingerWay * speed;
        if (!m_finger) {
            // The fingers hold the page, and a further swipe in the same direction adds to the one before
            m_finger = true;
            m_moments.clear();
            m_carried = m_speed * pixels > 0 ? m_speed : 0;
            m_left = 0;
        }
        m_moments.append({event.timestamp(), pixels});
        while (m_moments.size() > 2 && event.timestamp() - m_moments.constFirst().time > 90)
            m_moments.removeFirst();
        go(pixels, fingerPull);
        return true;
    }
    const QPoint turned = event.angleDelta();
    const int angle = sideways ? turned.x() + turned.y() : turned.y();
    if (!angle)
        return false;
    push(-angle / 120.0 * notch * speed);
    return true;
}

void Glide::push(double pixels)
{
    m_finger = false;
    if (m_pull != wheelPull)
        m_left = 0;
    go(pixels, wheelPull);
}

void Glide::go(double pixels, double pull)
{
    // The other way must act at once
    if (direction() * pixels < 0) {
        m_left = 0;
        m_speed *= 0.25;
    }
    if (!m_moving)
        m_clock.invalidate();
    m_left += pixels;
    m_pull = pull;
    m_past = false;
    m_moving = true;
}

// The desktop reports the end of a swipe but not its momentum
void Glide::letGo(quint64 time)
{
    m_finger = false;
    if (m_moments.size() < 2 || time - m_moments.constLast().time > 60)
        return;
    double way = 0;
    for (const Moment &moment : m_moments)
        way += moment.pixels;
    way -= m_moments.constFirst().pixels;
    const double seconds = (m_moments.constLast().time - m_moments.constFirst().time) / 1000.0;
    if (seconds <= 0)
        return;
    const double swipe = way / seconds;
    if (std::abs(swipe) < slowestSwipe * speed || swipe * m_moments.constLast().pixels < 0)
        return;
    const bool quick = m_moments.constLast().time - m_moments.constFirst().time < 250;
    go((swipe + (quick && m_carried * swipe > 0 ? 0.6 * m_carried : 0)) * coastTime, coastPull);
}

void Glide::stop()
{
    m_left = m_speed = 0;
    m_moving = m_past = false;
}

double Glide::next(const QQuickWindow *window)
{
    const double rate = window && window->screen() ? window->screen()->refreshRate() : 60;
    const double interval = 1 / qBound(30.0, rate, 500.0);
    // Pictures appear at even times, even if they are not prepared at even times
    double seconds = interval;
    if (m_clock.isValid()) {
        seconds = m_clock.nsecsElapsed() / 1e9;
        if (const double pictures = std::round(seconds / interval); pictures >= 1)
            seconds = qMin(pictures * interval, 0.05);
    }
    m_clock.start();
    return step(seconds);
}

double Glide::step(double seconds)
{
    if (!m_moving)
        return 0;
    const double fade = std::exp(-m_pull * seconds);
    double way = 0;
    if (m_past) {
        way = m_speed * (1 - fade) / m_pull;
        m_speed *= fade;
    } else {
        const double before = m_left;
        const double pulled = m_pull * m_left - m_speed;
        m_left = (m_left + pulled * seconds) * fade;
        m_speed = (m_speed + m_pull * pulled * seconds) * fade;
        way = before - m_left;
        // Faster than the goal was far: it runs out instead of coming back
        if (m_left * before < 0) {
            m_left = 0;
            m_past = true;
        }
    }
    if (std::abs(m_left) < 0.5 && std::abs(m_speed) < 12) {
        way += m_left;
        stop();
    }
    return way;
}
