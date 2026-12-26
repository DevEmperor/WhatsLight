#include "guard.h"

#include <QCoreApplication>
#include <QDBusConnection>
#include <QEvent>

using namespace Qt::StringLiterals;

Guard::Guard(QObject *parent)
    : QObject(parent)
{
    m_timer.setSingleShot(true);
    // Late by a second is fine and lets the computer sleep
    m_timer.setTimerType(Qt::CoarseTimer);
    connect(&m_timer, &QTimer::timeout, this, &Guard::look);
}

void Guard::setOn(bool on)
{
    if (m_on == on)
        return;
    m_on = on;
    auto bus = QDBusConnection::sessionBus();
    const auto service = u"org.freedesktop.ScreenSaver"_s;
    const auto signal = u"ActiveChanged"_s;
    if (on) {
        qApp->installEventFilter(this);
        bus.connect(service, {}, service, signal, this, SLOT(screenLocked(bool)));
    } else {
        qApp->removeEventFilter(this);
        bus.disconnect(service, {}, service, signal, this, SLOT(screenLocked(bool)));
    }
    restart();
    Q_EMIT changed();
}

void Guard::setSeconds(int seconds)
{
    if (m_seconds == seconds)
        return;
    m_seconds = seconds;
    restart();
    Q_EMIT changed();
}

bool Guard::eventFilter(QObject *object, QEvent *event)
{
    switch (event->type()) {
    case QEvent::KeyPress:
    case QEvent::MouseButtonPress:
    case QEvent::MouseMove:
    case QEvent::Wheel:
    case QEvent::TouchBegin:
        m_used.start();
        break;
    default:
        break;
    }
    return QObject::eventFilter(object, event);
}

void Guard::screenLocked(bool locked)
{
    if (locked && m_on)
        Q_EMIT expired();
}

void Guard::restart()
{
    m_used.start();
    if (m_on && m_seconds > 0)
        m_timer.start(m_seconds * 1000);
    else
        m_timer.stop();
}

void Guard::look()
{
    const qint64 left = m_seconds * 1000LL - m_used.elapsed();
    if (left > 0)
        return m_timer.start(int(left));
    Q_EMIT expired();
    m_timer.start(m_seconds * 1000);
}
