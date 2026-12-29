#pragma once

#include <QCryptographicHash>
#include <QFile>
#include <QNetworkAccessManager>
#include <QNetworkProxy>
#include <QObject>
#include <QPointer>
#include <QTimer>
#include <QVariantList>
#include <optional>
#include <qqmlregistration.h>

class KNotification;
class QNetworkReply;

// Newer versions of WhatsLight. Once a day it reads one small file from the releases at GitHub and says when there is
// something new. Nothing is installed without a click. docs/ARCHITECTURE.md explains the file and who signs it.
class Updater : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // "": nothing goes on, "looking", "loading", "ready": the next start is the new version, "failed"
    Q_PROPERTY(QString state READ state NOTIFY changed)
    // The newer one, or empty, and what is new in it
    Q_PROPERTY(QString version READ version NOTIFY changed)
    Q_PROPERTY(QStringList notes READ notes NOTIFY changed)
    // In bytes, and how much of it is there from 0 to 1
    Q_PROPERTY(double size READ size NOTIFY changed)
    Q_PROPERTY(double progress READ progress NOTIFY changed)
    Q_PROPERTY(QString problem READ problem NOTIFY changed)
    // When it looked the last time, in milliseconds since 1970, 0 for never
    Q_PROPERTY(double looked READ looked NOTIFY changed)
    // It can replace itself. Otherwise there is only the page with the download
    Q_PROPERTY(bool able READ able CONSTANT)
    // Looks once a day by itself
    Q_PROPERTY(bool daily READ daily WRITE setDaily NOTIFY dailyChanged)
    // A restart would interrupt something
    Q_PROPERTY(bool busy MEMBER m_busy NOTIFY busyChanged)
    // Somebody does not want this version for now, only the settings still mention it
    Q_PROPERTY(bool hidden READ hidden NOTIFY changed)
    // The one from the settings, WhatsLight uses no other way into the internet then
    Q_PROPERTY(QString proxy READ proxy WRITE setProxy NOTIFY proxyChanged)

public:
    struct Release {
        QString version;
        QStringList notes;
        QString file;
        qint64 size = 0;
        QByteArray sha256;
    };

    explicit Updater(QObject *parent = nullptr);
    ~Updater() override;

    QString state() const { return m_state; }
    QString version() const { return m_release ? m_release->version : QString(); }
    QStringList notes() const { return m_release ? m_release->notes : QStringList(); }
    double size() const { return m_release ? double(m_release->size) : 0; }
    double progress() const { return m_progress; }
    QString problem() const { return m_problem; }
    double looked() const;
    static bool able();
    bool hidden() const;
    bool daily() const { return m_daily; }
    void setDaily(bool daily);
    QString proxy() const { return m_proxy; }
    void setProxy(const QString &proxy);

    Q_INVOKABLE void look() { look(true); }
    Q_INVOKABLE void update();
    Q_INVOKABLE void cancel();
    // Now, whatever goes on
    Q_INVOKABLE void restart();
    Q_INVOKABLE void openPage();
    Q_INVOKABLE void hide();
    // What was new in this version and the ones before: maps with version, date and notes, the latest first. One that can
    // be installed stands above them, with "offered".
    Q_INVOKABLE QVariantList history() const;

    // The file with the news: {"signed": text, "signature": base64}. Nothing comes out if somebody else has signed it, or if
    // there is nothing for this system in it.
    static std::optional<Release> read(const QByteArray &file, const QByteArray &key);
    static bool newer(const QString &version, const QString &than);
    // Into the internet, for the address of a proxy from the settings
    static QNetworkProxy way(const QString &proxy);
    // Made-up chats can get their releases from WHATSLIGHT_TEST_RELEASES, signed with WHATSLIGHT_TEST_RELEASE_KEY
    static void allowTests();

    // What has to survive a restart, also for Installation
    static QVariant remembered(const QString &name);
    static void remember(const QString &name, const QVariant &value);

Q_SIGNALS:
    void changed();
    void dailyChanged();
    void busyChanged();
    void proxyChanged();
    // Somebody clicked the notification
    void newsWanted();

private:
    void look(bool asked);
    void lookIfDue();
    void set(const QString &state, const QString &problem = {});
    void tell();
    void tellDone();
    void arrived();
    void loaded();
    void restartWhenIdle();
    QNetworkReply *get(const QString &path);

    // The address of the releases
    QString m_source;
    QByteArray m_key;
    QNetworkAccessManager m_network;
    QTimer m_timer;
    QTimer m_idle;
    QString m_state;
    QString m_problem;
    QString m_proxy;
    std::optional<Release> m_release;
    double m_progress = 0;
    bool m_daily = false;
    bool m_busy = false;
    QPointer<QNetworkReply> m_reply;
    QPointer<KNotification> m_note;
    QFile m_file;
    QCryptographicHash m_hash{QCryptographicHash::Sha256};
};
