#pragma once

#include <QObject>
#include <QPointer>
#include <QTimer>
#include <QWindow>

// Opens the window where and as large as it was. Its size and whether it was maximized are kept in a file. On Wayland
// only the compositor knows where a window lies, so it is asked to remember that: programs name themselves with an id
// it gave them (xdg-session-management, which KWin and Qt have).
class WindowPlace : public QObject
{
    Q_OBJECT

public:
    // The id of the last time for Qt, to be added to the arguments before the application object exists
    static QList<QByteArray> arguments();
    // For another WhatsLight that takes the place of this one
    static void letGo();

    // Before the window is shown for the first time
    WindowPlace(QWindow *window, QObject *parent = nullptr);
    ~WindowPlace() override;

protected:
    bool eventFilter(QObject *object, QEvent *event) override;

private:
    void restore();
    void nameWindow();
    void note();
    void save();

    QPointer<QWindow> m_window;
    // The one to come back to from a maximized window
    QRect m_place;
    bool m_maximized = false;
    // The size to come back to for a window that starts maximized. The compositor does not know it then
    QSize m_normal;
    bool m_named = false;
    QTimer m_timer;
};
