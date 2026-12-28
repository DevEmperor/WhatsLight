#pragma once

#include <QObject>
#include <QQuickWindow>

class QQmlEngine;

// Uses the window like a person would, for tests with made-up chats. A script gets it as "hand".
// Every step waits a moment, so that the window can react.
class Hand : public QObject
{
    Q_OBJECT

public:
    Hand(QQuickWindow *window, QObject *parent);

    // Runs a file with JavaScript that knows window, Core, Ui, Desktop and hand
    void run(QQmlEngine *engine, const QString &file);
    bool failed() const { return m_failed > 0; }

    // Goes on in the window with this in its title. Without one it is the window of a call or a chat, or else the main one.
    Q_INVOKABLE void turnTo(const QString &title) { m_title = title; }
    // The titles of all open windows, the active one first
    Q_INVOKABLE QStringList windows() const;
    Q_INVOKABLE void resize(int width, int height);
    Q_INVOKABLE void closeWindow();

    Q_INVOKABLE void wait(int milliseconds);
    // Waits until the window was painted, which takes longer while the computer is busy
    Q_INVOKABLE void painted();
    Q_INVOKABLE void move(qreal x, qreal y);
    Q_INVOKABLE void click(qreal x, qreal y, bool right = false);
    Q_INVOKABLE void drag(qreal x, qreal y, qreal toX, qreal toY);
    Q_INVOKABLE void wheel(qreal x, qreal y, int notches);
    // Two fingers on a touchpad that move by so many pixels a few times and let go
    Q_INVOKABLE void swipe(qreal x, qreal y, int pixels, int times);
    // The middle of something visible with this text, name of an icon or hint. False if there is nothing.
    Q_INVOKABLE bool clickOn(const QString &text, bool right = false);
    Q_INVOKABLE bool hoverOn(const QString &text);
    Q_INVOKABLE bool sees(const QString &text);
    // Whether no dialog or menu is on its way in or out
    Q_INVOKABLE bool still() const;
    Q_INVOKABLE void type(const QString &text);
    // Like "Ctrl+F" or "Return"
    Q_INVOKABLE void press(const QString &keys);
    // Everything a screen reader finds in the window, as "Button: Attach". What can be used and has no name ends
    // with ": ?" and says where it is.
    Q_INVOKABLE QStringList spoken();
    // What the menu of the tray shows, "Recent chats/Noah" for an entry inside of another. Entries without a drawing
    // end with " ?", those with one in another colour than the first with " !"
    Q_INVOKABLE QStringList trayMenu() const;
    Q_INVOKABLE bool trayClick(const QString &entry);
    // The menu, and beside it the one behind an entry
    Q_INVOKABLE void trayPicture(const QString &file, const QString &entry = {});
    Q_INVOKABLE void picture(const QString &file);
    // What fails is saved as a picture beside the script
    Q_INVOKABLE void check(const QString &name, bool passed);

private:
    QQuickWindow *shown() const;
    QQuickItem *search(const QString &text, bool hints = true) const;
    QPointF middle(QQuickItem *item) const;

    QQuickWindow *m_window;
    QString m_file;
    QString m_title;
    int m_failed = 0;
};
