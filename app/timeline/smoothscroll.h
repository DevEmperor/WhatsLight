#pragma once

#include "glide.h"

#include <QPointer>
#include <QQuickItem>
#include <qqmlregistration.h>

// Lets a Flickable, ListView or GridView scroll like the messages, with wheel and touchpad. The one of Qt takes steps
// with a wheel and stops at once when the fingers leave the touchpad.
class SmoothScroll : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QQuickItem *target READ target WRITE setTarget NOTIFY targetChanged)
    // A small area in the middle of a page. It goes in smaller steps and leaves the wheel to the page that rolls past
    Q_PROPERTY(bool inside READ inside WRITE setInside)
    // Of everything, not only of this page
    Q_PROPERTY(qreal speed READ speed WRITE setSpeed)

public:
    using QObject::QObject;

    QQuickItem *target() const { return m_target; }
    void setTarget(QQuickItem *target);
    bool inside() const { return m_inside; }
    void setInside(bool inside)
    {
        m_inside = inside;
        m_glide.reach = inside ? 0.4 : 1;
    }
    static qreal speed() { return Glide::speed; }
    static void setSpeed(qreal speed) { Glide::speed = qBound(0.1, speed, 10.0); }
    Q_INVOKABLE void by(qreal pixels);
    bool eventFilter(QObject *object, QEvent *event) override;

Q_SIGNALS:
    void targetChanged();

private:
    struct Range {
        double first;
        double last;
    };
    double number(const char *name) const;
    bool sideways() const;
    Range range(bool sideways) const;
    void follow(QQuickWindow *window);
    void start();
    void frame();

    QPointer<QQuickItem> m_target;
    QMetaObject::Connection m_frames;
    Glide m_glide;
    double m_at = 0;      // where the page is, finer than what is painted
    double m_written = 0; // what the page was told
    Range m_range{};
    bool m_inside = false;
};
