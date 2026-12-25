#pragma once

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
class QMenu;
class QQmlEngine;
class QJSEngine;
class QSoundEffect;

// Everything outside the window: tray, notifications, tones, clipboard, files and the start with the desktop
class Desktop : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString version READ version CONSTANT)
    Q_PROPERTY(bool autostart READ autostart WRITE setAutostart NOTIFY autostartChanged)
    // Closing the window leaves the app in the tray
    Q_PROPERTY(bool hasTray READ hasTray NOTIFY trayChanged)
    // Whether camera, microphone and other programs may be used. Not with made-up chats.
    Q_PROPERTY(bool real READ outside CONSTANT)
    // Files that are made ready for sending
    Q_PROPERTY(int preparing READ preparing NOTIFY preparingChanged)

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
    bool hasTray() const { return m_tray; }

    Q_INVOKABLE void showTray(bool on);
    Q_INVOKABLE void setUnread(int chats, int messages);
    // data as in the core's event "notify"
    Q_INVOKABLE void notify(const QVariantMap &data);
    Q_INVOKABLE void closeNotification(const QString &chat);
    // data as in the core's event "call"
    Q_INVOKABLE void announceCall(const QVariantMap &data);
    Q_INVOKABLE void closeCall();
    // The computer stays awake during a call, with the screen on if there is something to see. Music pauses if wanted.
    Q_INVOKABLE void callRunning(bool running, bool screenOn, bool pauseMusic);
    Q_INVOKABLE void keepAbove(QWindow *window, bool on);

    // "message", "sent"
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
    Q_INVOKABLE static QString formatSize(qint64 bytes);

Q_SIGNALS:
    void autostartChanged();
    void trayChanged();
    void preparingChanged();
    void notPrepared(const QString &error);
    void openChat(const QString &chat, const QString &message);
    void reply(const QString &chat, const QString &text);
    void markRead(const QString &chat);
    void answerCall();
    void declineCall();
    void quitRequested();
    void toggleRequested();

private:
    void refreshTray();

    bool m_outside = true;
    int m_unread = 0;
    int m_preparing = 0;
    QPointer<QWindow> m_window;
    KStatusNotifierItem *m_tray = nullptr;
    QHash<QString, QPointer<KNotification>> m_notifications;
    QPointer<KNotification> m_call;
    CallSession *m_session = nullptr;
    QHash<QString, QSoundEffect *> m_sounds;
    QString m_tone;
};
