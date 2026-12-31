#pragma once

#include <QAccessible>
#include <QHash>
#include <QObject>
#include <QPointer>
#include <QSet>
#include <QVariantMap>
#include <QWindow>
#include <memory>
#include <qqmlregistration.h>

class CallSession;
class KNotification;
class KStatusNotifierItem;
class QMediaPlayer;
class QMenu;
class QQmlEngine;
class QJSEngine;
class QSoundEffect;
class TrayMenu;

// Everything outside the window: tray, notifications, tones, clipboard, files and the start with the desktop
class Desktop : public QObject, private QAccessible::ActivationObserver
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString version READ version CONSTANT)
    // Of the window, such as "pt-BR", and those there are: [{code, name}]
    Q_PROPERTY(QString language READ language CONSTANT)
    Q_PROPERTY(QVariantList languages READ languages CONSTANT)
    Q_PROPERTY(bool autostart READ autostart WRITE setAutostart NOTIFY autostartChanged)
    // It then has only the icon in the tray
    Q_PROPERTY(bool startsHidden READ startsHidden WRITE setStartsHidden NOTIFY autostartChanged)
    // Closing the window leaves the app in the tray
    Q_PROPERTY(bool hasTray READ hasTray NOTIFY trayChanged)
    // Its icon in one colour, which the desktop fits to the panel
    Q_PROPERTY(bool plainTray READ plainTray WRITE setPlainTray NOTIFY trayChanged)
    // A dot on it says that something came
    Q_PROPERTY(bool trayDot READ trayDot WRITE setTrayDot NOTIFY trayChanged)
    // Whether camera, microphone and other programs may be used. Not with made-up chats.
    Q_PROPERTY(bool real READ outside CONSTANT)
    // Files that are made ready for sending
    Q_PROPERTY(int preparing READ preparing NOTIFY preparingChanged)
    // In a window with a single chat
    Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
    // No notifications for now, which the tray shows in its icon and its menu
    Q_PROPERTY(bool quiet READ quiet WRITE setQuiet NOTIFY trayChanged)
    // What the menu of the tray knows: {accounts and recent: as the core's values with these names, linked, locked,
    // lockable: there is a code to lock with, unread: there is something to read, call: "", "incoming", "running" or
    // "muted"}
    Q_PROPERTY(QVariantMap menu READ menu WRITE setMenu NOTIFY menuChanged)
    // A screen reader is there, only then the messages need a name
    Q_PROPERTY(bool readAloud READ readAloud NOTIFY readAloudChanged)

public:
    // No default for the parent: QML would prefer a second object of its own over create()
    explicit Desktop(QObject *parent);
    ~Desktop() override;
    static Desktop *create(QQmlEngine *, QJSEngine *);

    // Off for made-up chats, so nothing appears outside their window
    void setOutside(bool outside) { m_outside = outside; }
    static bool outside();
    void setWindow(QWindow *window);
    QWindow *window() const { return m_window; }
    // Shows a window in front of the others
    static void bring(QWindow *window);
    // What the desktop gave along with a click: with it a window may come to the front
    static void allow(const QString &token);
    void allowTray();
    // The window a chat has for itself, or none any more
    void setChatWindow(const QString &account, const QString &chat, QWindow *window);
    Q_INVOKABLE bool hasWindow(const QString &account, const QString &chat) const;
    // False if there is none. Without an account it may be any
    Q_INVOKABLE bool raiseChat(const QString &account, const QString &chat);
    // From one window to the one with this chat, or to the one with the list without a chat, see Ui.take()
    Q_INVOKABLE void handOver(const QString &account, const QString &chat, const QString &what, const QVariantMap &data);
    // Something is half done in the window of a chat and would be lost
    Q_INVOKABLE void setBusy(int pane, bool busy);
    bool busy() const { return !m_busy.isEmpty(); }

    QString version() const;
    static QString language();
    static QVariantList languages();
    bool autostart() const;
    void setAutostart(bool on);
    bool startsHidden() const;
    void setStartsHidden(bool hidden);
    bool hasTray() const { return m_tray; }
    bool plainTray() const { return m_plainTray; }
    void setPlainTray(bool plain);
    bool trayDot() const { return m_trayDot; }
    void setTrayDot(bool dot);
    bool quiet() const { return m_quiet; }
    void setQuiet(bool quiet);
    QVariantMap menu() const { return m_menu; }
    void setMenu(const QVariantMap &menu);
    QMenu *trayMenu() const;
    static bool readAloud() { return QAccessible::isActive(); }

    Q_INVOKABLE void showTray(bool on);
    Q_INVOKABLE void setUnread(int chats, int messages);
    // data as in the core's event "notify"
    Q_INVOKABLE void notify(const QVariantMap &data);
    // Those of all chats of the account without a chat
    Q_INVOKABLE void closeNotification(const QString &account, const QString &chat);
    // data as in the core's event "call"
    Q_INVOKABLE void announceCall(const QVariantMap &data);
    Q_INVOKABLE void closeCall();
    // The computer stays awake during a call, with the screen on if there is something to see. Music pauses if wanted.
    Q_INVOKABLE void callRunning(bool running, bool screenOn, bool pauseMusic);
    Q_INVOKABLE void keepAbove(QWindow *window, bool on);

    // Name of a file in sounds/, or the path of one elsewhere. "none" is silent.
    Q_INVOKABLE void play(const QString &sound);
    // "ringtone", "ringback" or "" for silence
    Q_INVOKABLE void setTone(const QString &tone);

    Q_INVOKABLE void copy(const QString &text);
    // Copies the text selected in a message, if there is any
    Q_INVOKABLE bool copySelection();
    Q_INVOKABLE QString selection() const;
    Q_INVOKABLE void clearSelection();
    Q_INVOKABLE void copyPicture(const QString &path);
    Q_INVOKABLE void copyImage(const QVariant &image);
    // How many pixels one of the page has in this window. Screen.devicePixelRatio rounds up, 2 instead of 1.375
    Q_INVOKABLE static qreal pixels(QWindow *window) { return window ? window->devicePixelRatio() : 1; }
    // Files on the clipboard, or its picture as a new file. Empty if there is only text.
    Q_INVOKABLE QStringList clipboardFiles();
    Q_INVOKABLE static QStringList localFiles(const QList<QUrl> &urls);
    // Of a folder, or of a file that need not be there yet
    Q_INVOKABLE static QString localPath(const QUrl &url) { return url.toLocalFile(); }
    // name, size, picture, video
    Q_INVOKABLE static QVariantMap describe(const QString &path);
    // Sends files: {files: [{path, caption, from, to, mute, gif}], hd, documents, …}. Pictures are made smaller and lose
    // what the camera wrote into them, such as the place. Videos are cut and converted if necessary. pane and account say
    // which window asks, which may be gone by the time everything is ready.
    Q_INVOKABLE void sendFiles(const QVariantMap &request);
    // A name for a file that something for sending can be written to
    Q_INVOKABLE static QString newFile(const QString &kind, const QString &ending);
    int preparing() const { return m_preparing; }

    Q_INVOKABLE void openUrl(const QString &url);
    // Opens the folder of a file with the file selected
    Q_INVOKABLE void showFile(const QString &path);
    Q_INVOKABLE void raise();
    // Gives memory back to the system after the content of the closed window is gone
    Q_INVOKABLE void tidy();
    // Quits and starts again, for settings that only count from the start
    Q_INVOKABLE void restart();
    bool restarting() const { return m_restarting; }
    // The window was closed then and stays so
    bool restartsHidden() const { return m_restartsHidden; }
    // The program has another place now, which the entry for the start with the desktop has to know
    void moved();
    static Desktop *instance();
    Q_INVOKABLE static QString formatSize(qint64 bytes);
    // "Germany" for "DE"
    Q_INVOKABLE static QString country(const QString &code);

Q_SIGNALS:
    void autostartChanged();
    void trayChanged();
    void preparingChanged();
    // The number of the window that wanted to send it, as in Core
    void notPrepared(const QString &error, int pane);
    void busyChanged();
    void handedOver(const QString &account, const QString &chat, const QString &what, const QVariantMap &data);
    // From notifications. Without a chat it is about the account itself.
    void openChat(const QString &account, const QString &chat, const QString &message);
    void reply(const QString &account, const QString &chat, const QString &text);
    void markRead(const QString &account, const QString &chat);
    // A button the core has put there, by its name
    void notificationAction(const QString &account, const QString &chat, const QString &message, const QString &name);
    void accountRequested(const QString &account);
    void answerCall();
    void declineCall();
    void quitRequested();
    void toggleRequested();
    void menuChanged();
    void readAloudChanged();
    // "hour", "tomorrow", "always", or "" for the end of it
    void quietRequested(const QString &length);
    void lockRequested();
    // From the command line, the file manager or the entry in the application menu
    void sendRequested(const QStringList &files);
    void pageRequested(const QString &page);
    void callKeyPressed(const QString &what);

private:
    void accessibilityActiveChanged(bool) override { Q_EMIT readAloudChanged(); }
    void refreshTray();
    void refreshToolTip();
    static void writeAutostart(bool hidden);
    void playUnlessQuiet(const QString &sound);

    bool m_outside = true;
    bool m_quiet = false;
    bool m_plainTray = false;
    bool m_trayDot = false;
    bool m_restarting = false;
    bool m_restartsHidden = false;
    int m_unread = 0;
    int m_unreadChats = 0;
    int m_preparing = 0;
    QPointer<QWindow> m_window;
    // By account and chat
    QHash<QPair<QString, QString>, QPointer<QWindow>> m_chatWindows;
    QSet<int> m_busy;
    KStatusNotifierItem *m_tray = nullptr;
    QString m_trayToken; // the last one that was used
    // Belongs to the tray
    QPointer<TrayMenu> m_trayMenu;
    QVariantMap m_menu;
    QMediaPlayer *m_player = nullptr;
    // By account and chat
    QHash<QPair<QString, QString>, QList<QPointer<KNotification>>> m_notifications;
    QPointer<KNotification> m_call;
    CallSession *m_session = nullptr;
    QHash<QString, QSoundEffect *> m_sounds;
    QString m_tone;
};
