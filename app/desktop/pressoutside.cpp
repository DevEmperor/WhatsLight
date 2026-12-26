#include "pressoutside.h"

#include <QGuiApplication>
#include <QMouseEvent>
#include <QQuickWindow>
#include <QTimer>
#include <QTouchEvent>

void PressOutside::setActive(bool active)
{
    if (active == m_active)
        return;
    m_active = active;
    watch();
    Q_EMIT changed();
}

// Every event of the app comes by, so only while there is something to see
void PressOutside::watch()
{
    const bool wanted = m_active || m_closing;
    if (wanted == m_watching)
        return;
    m_watching = wanted;
    if (wanted)
        qApp->installEventFilter(this);
    else
        qApp->removeEventFilter(this);
}

bool PressOutside::eventFilter(QObject *object, QEvent *event)
{
    const bool mouse = event->type() == QEvent::MouseButtonPress;
    if (m_active && (mouse || event->type() == QEvent::TouchBegin)) {
        if (const auto *window = qobject_cast<QQuickWindow *>(object)) {
            const QPointF at = mouse ? static_cast<QMouseEvent *>(event)->scenePosition()
                                     : static_cast<QTouchEvent *>(event)->points().constFirst().scenePosition();
            if (!m_inside || window != m_inside->window() || !m_inside->contains(m_inside->mapFromScene(at))) {
                // A right click opens its menu again at the new place
                m_closing = !mouse || static_cast<QMouseEvent *>(event)->button() == Qt::LeftButton;
                Q_EMIT pressed();
            }
        }
    } else if (m_closing && (event->type() == QEvent::MouseButtonRelease || event->type() == QEvent::TouchEnd)
               && qobject_cast<QQuickWindow *>(object)) {
        // The click belongs to this release and is still to come
        QTimer::singleShot(0, this, [this] {
            m_closing = false;
            watch();
            Q_EMIT changed();
        });
    }
    return QObject::eventFilter(object, event);
}
