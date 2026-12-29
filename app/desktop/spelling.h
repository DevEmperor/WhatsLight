#pragma once

#include <QHash>
#include <QMap>
#include <QNetworkAccessManager>
#include <QObject>
#include <QPointer>
#include <QSet>
#include <QStringList>
#include <QThreadPool>
#include <QVariantList>
#include <memory>
#include <qqmlregistration.h>
#include <vector>

class QJSEngine;
class QNetworkReply;
class QQmlEngine;

// Which words are wrong, in several languages at once and apart from the language of the window. The dictionaries are
// the ones of Hunspell: those the system has, and others from LibreOffice that somebody downloads by a click. They are
// read only once somebody writes, and all windows share them.
class Spelling : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool on MEMBER m_on WRITE setOn NOTIFY changed)
    // Codes such as "de_DE". Without any it takes the ones of the app and the desktop
    Q_PROPERTY(QStringList wanted MEMBER m_wanted WRITE setWanted NOTIFY changed)
    // Those of them that are here
    Q_PROPERTY(QStringList used MEMBER m_used NOTIFY changed)
    // All there are, by name: [{code, name, here, own, near, size}]. "own" ones were downloaded here, and "near" are those
    // of the app and the desktop
    Q_PROPERTY(QVariantList languages READ languages NOTIFY listed)
    // How far each download is, from 0 to 1, by code
    Q_PROPERTY(QVariantMap downloads READ downloads NOTIFY progressed)
    // The one from the settings
    Q_PROPERTY(QString proxy MEMBER m_proxy WRITE setProxy NOTIFY changed)

public:
    // Files that are made for this, not the ones of the user
    explicit Spelling(const QString &folder, bool madeUp, QObject *parent = nullptr);
    ~Spelling() override;
    static Spelling *create(QQmlEngine *, QJSEngine *);
    static Spelling *instance();

    void setOn(bool on);
    void setWanted(const QStringList &wanted);
    void setProxy(const QString &proxy);
    QVariantList languages() const;
    QVariantMap downloads() const;

    // Nothing is wrong before the dictionaries are there, changed() tells when that is
    bool isWrong(const QString &word);
    // First those of the language that most words around it are from, or the best ones of each in turn if that is not clear
    QStringList suggestions(const QString &word, const QStringList &around, int most);
    // Words of the user, right in every language
    void learn(const QString &word);
    void forget(const QString &word);
    bool learned(const QString &word) const;

    Q_INVOKABLE QString nameOf(const QString &code) const;
    Q_INVOKABLE void download(const QString &code);
    Q_INVOKABLE void cancel(const QString &code);
    Q_INVOKABLE void remove(const QString &code);

Q_SIGNALS:
    void changed();
    void listed();
    void progressed();
    void downloaded(const QString &code);
    void failed(const QString &code, const QString &why);

private:
    struct Dictionary;
    struct Offer {
        QString path;
        qint64 sizes[2]; // of the rules and of the words
        QByteArray sums[2];
    };
    struct Download {
        QPointer<QNetworkReply> reply;
        QByteArray parts[2];
        int part = 0;
        double progress = 0;
    };

    void look();
    void wake();
    void refresh();
    void next(const QString &code);
    void arrived(const QString &code);
    void end(const QString &code);
    void keepWords();
    QString ownFile(const QString &code, bool words) const;
    QStringList nearby() const;
    std::vector<Dictionary *> judges(const QString &word) const;

    QString m_folder;
    // Where the dictionaries come from
    QString m_source;
    QStringList m_places;
    bool m_on = true;
    QStringList m_wanted;
    QStringList m_used;
    QString m_proxy;
    // Its file without the ending, by code
    QMap<QString, QString> m_here;
    QMap<QString, Offer> m_offers;
    QHash<QString, std::shared_ptr<Dictionary>> m_loaded;
    QSet<QString> m_loading;
    QSet<QString> m_words;
    // The same words are asked for with every letter somebody types
    QHash<QString, bool> m_known;
    QHash<QString, Download> m_downloads;
    QNetworkAccessManager m_network;
    // The last one, so it is the first to go and waits for what still reads a dictionary
    QThreadPool m_threads;
};
