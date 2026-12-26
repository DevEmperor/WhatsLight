#pragma once

#include <QElapsedTimer>
#include <QObject>
#include <QTimer>
#include <qqmlregistration.h>

// Says when nobody has used the app for a while, or when the desktop locks its screen
class Guard : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(bool on MEMBER m_on WRITE setOn NOTIFY changed)
    // 0 waits only for the screen lock
    Q_PROPERTY(int seconds MEMBER m_seconds WRITE setSeconds NOTIFY changed)

public:
    explicit Guard(QObject *parent = nullptr);

    void setOn(bool on);
    void setSeconds(int seconds);

Q_SIGNALS:
    void changed();
    void expired();

protected:
    bool eventFilter(QObject *object, QEvent *event) override;

private Q_SLOTS:
    void screenLocked(bool locked);

private:
    void restart();
    void look();

    bool m_on = false;
    int m_seconds = 0;
    QElapsedTimer m_used;
    QTimer m_timer;
};
