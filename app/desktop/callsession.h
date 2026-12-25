#pragma once

#include <QObject>
#include <QStringList>

class QWindow;

// What the desktop does for as long as a call goes on: it stays awake, and other programs stop their music
class CallSession : public QObject
{
    Q_OBJECT

public:
    using QObject::QObject;
    ~CallSession() override;

    // Again with other values while the call goes on is fine
    void start(bool screenOn, bool pauseMusic);
    void end();

    // Keeps a window in front of all others. Wayland has no request for that, so KWin gets asked by its own means.
    static void keepAbove(QWindow *window, bool on);

private:
    void stayAwake(bool screenOn);
    void sleepAgain();
    void pausePlayers();
    void resumePlayers();

    // Counts up with every start and end, so late answers find out that nobody waits for them
    int m_turn = 0;
    bool m_running = false;
    bool m_screenOn = false;
    bool m_paused = false;
    QString m_request;
    uint m_cookie = 0;
    QStringList m_players;
};
