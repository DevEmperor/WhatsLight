#pragma once

#include <QElapsedTimer>
#include <QList>

class QQuickWindow;
class QWheelEvent;

// The motion of everything that scrolls: a spring without swinging pulls the page to where it is to go. It starts and
// ends softly, and a further turn of the wheel only moves the goal, so the speed never jumps.
class Glide
{
public:
    static inline double speed = 1; // from the settings
    double reach = 1;               // share of the usual way, so that a small area does not skip lines

    Glide() = default;
    ~Glide();
    Q_DISABLE_COPY_MOVE(Glide)

    // Whoever is scrolled keeps the wheel for a moment, even if a small area comes under the pointer on the way
    bool heldElsewhere() const;
    bool held() const;

    // Whether the event was for this direction. Positive pixels go down or to the right.
    bool take(const QWheelEvent &event, bool sideways = false);
    void push(double pixels);
    void stop();

    bool moving() const { return m_moving; }
    // Where the way goes at the moment, 0 at rest
    double direction() const { return m_left != 0 ? m_left : m_speed; }

    // Pixels to go in the time since the last call
    double next(const QQuickWindow *window);
    double step(double seconds);

private:
    struct Moment {
        quint64 time;
        double pixels;
    };
    bool accept(const QWheelEvent &event, bool sideways);
    void go(double pixels, double pull);
    void letGo(quint64 time);

    static inline const Glide *s_holder = nullptr;
    static inline QElapsedTimer s_held;

    double m_left = 0;  // pixels to the goal
    double m_speed = 0; // pixels per second
    double m_pull = 0;  // strength of the spring
    double m_carried = 0;
    bool m_moving = false;
    bool m_past = false; // beyond the goal, only slows down
    bool m_finger = false;
    QList<Moment> m_moments;
    QElapsedTimer m_clock;
};
