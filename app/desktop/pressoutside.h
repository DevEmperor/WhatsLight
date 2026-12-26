#pragma once

#include <QPointer>
#include <QQuickItem>
#include <qqmlregistration.h>

// Says that a press landed beside an open menu, before anything in the window hears of it. The menu closes, and the
// press goes on to what lies there, like in WhatsApp Web. The menus of Qt keep such a press for themselves and stay
// open below a tool tip.
class PressOutside : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(bool active MEMBER m_active WRITE setActive NOTIFY changed)
    Q_PROPERTY(QQuickItem *inside MEMBER m_inside NOTIFY changed)
    // Until the button that was pressed is up again. A click on the button of a menu is only to close it.
    Q_PROPERTY(bool closing MEMBER m_closing NOTIFY changed)

public:
    using QObject::QObject;

    void setActive(bool active);
    bool eventFilter(QObject *object, QEvent *event) override;

Q_SIGNALS:
    void changed();
    void pressed();

private:
    void watch();

    QPointer<QQuickItem> m_inside;
    bool m_active = false;
    bool m_closing = false;
    bool m_watching = false;
};
