#pragma once

#include <QAccessible>
#include <QHash>
#include <QObject>
#include <QPointer>
#include <QVariantMap>
#include <QWindow>
#include <memory>
#include <qqmlregistration.h>

class CallSession;
class KNotification;
class KStatusNotifierItem;
class QAction;
class QMediaPlayer;
class QMenu;
class QQmlEngine;
class QJSEngine;
class QSoundEffect;

// Everything outside the window: tray, notifications, tones, clipboard, files and the start with the desktop
class Desktop : public QObject, private QAccessible::ActivationObserver
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString version READ version CONSTANT)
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
    // No notifications for now, which the tray shows in its icon and its menu
    Q_PROPERTY(bool quiet READ quiet WRITE setQuiet NOTIFY trayChanged)
    // What the menu of the tray shows as well: whether there is a code to lock with
    Q_PROPERTY(bool lockable MEMBER m_lockable NOTIFY menuChanged)
    // The accounts as in the core's value "accounts", which the menu lists if there are several
    Q_PROPERTY(QVariantList accounts MEMBER m_accounts NOTIFY menuChanged)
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

    QString version() const;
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
    // Files on the clipboard, or its picture as a new file. Empty if there is only text.
    Q_INVOKABLE QStringList clipboardFiles();
    Q_INVOKABLE static QStringList localFiles(const QList<QUrl> &urls);
    // Of a folder, or of a file that need not be there yet
    Q_INVOKABLE static QString localPath(const QUrl &url) { return url.toLocalFile(); }
    // name, size, picture, video
    Q_INVOKABLE static QVariantMap describe(const QString &path);
    // Sends files: {files: [{path, caption, from, to, mute, gif}], hd, documents, …}. Pictures are made smaller and lose
    // what the camera wrote into them, such as the place. Videos are cut and converted if necessary.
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
    void notPrepared(const QString &error);
    // From notifications. Without a chat it is about the account itself.
    void openChat(const QString &account, const QString &chat, const QString &message);
    void reply(const QString &account, const QString &chat, const QString &text);
    void markRead(const QString &account, const QString &chat);
    void accountRequested(const QString &account);
    void answerCall();
    void declineCall();
    void quitRequested();
    void toggleRequested();
    void menuChanged();
    void readAloudChanged();
    void quietRequested(bool on);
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
    void refreshMenu();
    void playUnlessQuiet(const QString &sound);

    bool m_outside = true;
    bool m_quiet = false;
    bool m_lockable = false;
    bool m_plainTray = false;
    bool m_trayDot = false;
    bool m_restarting = false;
    bool m_restartsHidden = false;
    int m_unread = 0;
    int m_unreadChats = 0;
    int m_preparing = 0;
    QPointer<QWindow> m_window;
    KStatusNotifierItem *m_tray = nullptr;
    // Both belong to the menu of the tray
    QPointer<QAction> m_quietAction;
    QPointer<QAction> m_lockAction;
    QVariantList m_accounts;
    QList<QPointer<QAction>> m_accountActions;
    QMediaPlayer *m_player = nullptr;
    // By account and chat
    QHash<QPair<QString, QString>, QList<QPointer<KNotification>>> m_notifications;
    QPointer<KNotification> m_call;
    CallSession *m_session = nullptr;
    QHash<QString, QSoundEffect *> m_sounds;
    QString m_tone;
};
