#include "updater.h"

#include "desktop.h"
#include "installation.h"
#include "whatslight_core.h"

#include <KNotification>
#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkReply>
#include <QRegularExpression>
#include <QSaveFile>
#include <QStandardPaths>
#include <QVersionNumber>

using namespace Qt::StringLiterals;

namespace {
const QString home = u"https://github.com/DevEmperor/WhatsLight/releases"_s;
const QString thisSystem = u"linux-x86_64"_s;
constexpr qint64 day = 24 * 60 * 60 * 1000;
constexpr qint64 mostOfNews = 200'000;
bool tests = false;

QString memory()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericStateLocation) + u"/whatslight/update.json"_s;
}

QJsonObject known()
{
    QFile file(memory());
    return file.open(QIODevice::ReadOnly) ? QJsonDocument::fromJson(file.readAll()).object() : QJsonObject();
}

QByteArray content(const QString &name)
{
    QFile file(name);
    return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
}

const uint8_t *bytes(const QByteArray &data)
{
    return reinterpret_cast<const uint8_t *>(data.constData());
}

// Links and stars of the changelog are only for GitHub
QString plain(QString line)
{
    static const QRegularExpression link(u"\\[([^\\]]*)\\]\\([^)]*\\)"_s);
    static const QRegularExpression marks(u"[*`]"_s);
    return line.replace(link, u"\\1"_s).remove(marks);
}
} // namespace

void Updater::allowTests()
{
    tests = qEnvironmentVariableIsSet("WHATSLIGHT_TEST_RELEASES");
}

QVariant Updater::remembered(const QString &name)
{
    return known().value(name).toVariant();
}

void Updater::remember(const QString &name, const QVariant &value)
{
    QJsonObject all = known();
    if (value.isValid())
        all[name] = QJsonValue::fromVariant(value);
    else
        all.remove(name);
    QDir().mkpath(QFileInfo(memory()).path());
    QSaveFile file(memory());
    if (file.open(QIODevice::WriteOnly)) {
        file.write(QJsonDocument(all).toJson());
        file.commit();
    }
}

Updater::Updater(QObject *parent)
    : QObject(parent)
    , m_source(home)
    , m_key(content(u":/desktop/release-key.der"_s))
{
    m_idle.setInterval(2000);
    connect(&m_idle, &QTimer::timeout, this, &Updater::restartWhenIdle);
    // A computer that sleeps in between does not count the time, so it looks at the clock
    m_timer.setInterval(30 * 60 * 1000);
    connect(&m_timer, &QTimer::timeout, this, &Updater::lookIfDue);
    if (tests) {
        m_source = qEnvironmentVariable("WHATSLIGHT_TEST_RELEASES");
        m_key = content(qEnvironmentVariable("WHATSLIGHT_TEST_RELEASE_KEY"));
    }
    // The first start of a new version
    if (!Desktop::outside())
        return;
    if (const QString before = remembered(u"updated_from"_s).toString(); !before.isEmpty()) {
        remember(u"updated_from"_s, {});
        if (newer(QCoreApplication::applicationVersion(), before))
            QTimer::singleShot(1500, this, &Updater::tellDone);
    }
}

Updater::~Updater()
{
    cancel();
}

void Updater::setDaily(bool daily)
{
    if (daily == m_daily)
        return;
    m_daily = daily;
    if (daily) {
        // Not while everything else starts
        QTimer::singleShot(m_source == home ? 60'000 : 50, this, [this] {
            if (!m_daily)
                return;
            // One that was found before this start is still there
            if (!m_release && newer(remembered(u"told"_s).toString(), QCoreApplication::applicationVersion()))
                look(false);
            else
                lookIfDue();
        });
        m_timer.start();
    } else {
        m_timer.stop();
    }
    Q_EMIT dailyChanged();
}

QNetworkProxy Updater::way(const QString &proxy)
{
    const QUrl url(proxy);
    const auto kind = proxy.isEmpty() ? QNetworkProxy::DefaultProxy
        : url.scheme().startsWith("socks"_L1) ? QNetworkProxy::Socks5Proxy
                                              : QNetworkProxy::HttpProxy;
    return {kind, url.host(), quint16(url.port(kind == QNetworkProxy::Socks5Proxy ? 1080 : 8080)),
            url.userName(QUrl::FullyDecoded), url.password(QUrl::FullyDecoded)};
}

void Updater::setProxy(const QString &proxy)
{
    if (proxy == m_proxy)
        return;
    m_proxy = proxy;
    m_network.setProxy(way(proxy));
    Q_EMIT proxyChanged();
}

bool Updater::able()
{
    return Installation::portable();
}

double Updater::looked() const
{
    return remembered(u"looked"_s).toDouble();
}

bool Updater::newer(const QString &version, const QString &than)
{
    return QVersionNumber::fromString(version) > QVersionNumber::fromString(than);
}

QVariantList Updater::history() const
{
    constexpr qsizetype most = 8;
    static const QRegularExpression heading(u"^## (\\S+) \\((.+)\\)$"_s);
    QVariantList versions;
    if (m_release && !m_release->notes.isEmpty())
        versions.append(QVariantMap{{u"version"_s, m_release->version}, {u"date"_s, QString()}, {u"notes"_s, m_release->notes}, {u"offered"_s, true}});
    QString version;
    QString date;
    QStringList notes;
    // Only the first list of each version is meant for this
    bool ended = false;
    const auto keep = [&] {
        if (!notes.isEmpty())
            versions.append(QVariantMap{{u"version"_s, version}, {u"date"_s, date}, {u"notes"_s, notes}, {u"offered"_s, false}});
        notes.clear();
        ended = false;
    };
    const QStringList lines = QString::fromUtf8(content(u":/desktop/CHANGELOG.md"_s)).split(u'\n');
    for (const QString &line : lines) {
        if (const auto found = heading.match(line); found.hasMatch()) {
            keep();
            if (versions.size() >= most)
                break;
            version = found.captured(1);
            date = found.captured(2);
        } else if (version.isEmpty() || ended) {
            continue;
        } else if (line.startsWith("- "_L1)) {
            notes += plain(line.sliced(2));
        } else if (line.startsWith("  "_L1) && !notes.isEmpty()) {
            notes.last() += u' ' + plain(line.trimmed());
        } else if (!notes.isEmpty()) {
            ended = true;
        }
    }
    keep();
    return versions;
}

std::optional<Updater::Release> Updater::read(const QByteArray &file, const QByteArray &key)
{
    const QJsonObject outside = QJsonDocument::fromJson(file).object();
    const QByteArray text = outside[u"signed"].toString().toUtf8();
    const QByteArray signature = QByteArray::fromBase64(outside[u"signature"].toString().toLatin1());
    // The first line keeps a signature from being used for anything else
    const QByteArray whole = "WhatsLight release\n" + text;
    if (text.isEmpty() || !whatslight_signed(bytes(key), size_t(key.size()), bytes(whole), size_t(whole.size()), bytes(signature), size_t(signature.size())))
        return {};
    const QJsonObject news = QJsonDocument::fromJson(text).object();
    Release release;
    release.version = news[u"version"].toString();
    const QJsonArray notes = news[u"notes"].toArray();
    for (const QJsonValue &note : notes)
        release.notes += note.toString();
    const QJsonObject mine = news[u"files"][thisSystem].toObject();
    release.file = mine[u"name"].toString();
    release.size = mine[u"size"].toInteger();
    release.sha256 = QByteArray::fromHex(mine[u"sha256"].toString().toLatin1());
    static const QRegularExpression number(u"\\A[0-9]+\\.[0-9]+\\.[0-9]+\\z"_s);
    static const QRegularExpression name(u"\\A[A-Za-z0-9][A-Za-z0-9._-]*\\z"_s);
    if (!number.match(release.version).hasMatch() || !name.match(release.file).hasMatch() || release.size <= 0 || release.sha256.size() != 32)
        return {};
    return release;
}

void Updater::set(const QString &state, const QString &problem)
{
    m_state = state;
    m_problem = problem;
    Q_EMIT changed();
}

QNetworkReply *Updater::get(const QString &path)
{
    QNetworkRequest request{QUrl(m_source + path)};
    request.setHeader(QNetworkRequest::UserAgentHeader, u"WhatsLight"_s);
    request.setTransferTimeout(30'000);
    return m_network.get(request);
}

void Updater::lookIfDue()
{
    if (m_daily && std::abs(double(QDateTime::currentMSecsSinceEpoch()) - looked()) >= day)
        look(false);
}

void Updater::look(bool asked)
{
    // Made-up chats ask nobody
    if ((!m_state.isEmpty() && m_state != "failed"_L1) || (!Desktop::outside() && m_source == home))
        return;
    m_reply = get(u"/latest/download/release.json"_s);
    m_reply->setProperty("asked", asked);
    connect(m_reply, &QNetworkReply::finished, this, &Updater::arrived);
    connect(m_reply, &QNetworkReply::downloadProgress, m_reply, [reply = m_reply.get()](qint64 there) {
        if (there > mostOfNews)
            reply->abort();
    });
    set(u"looking"_s);
}

void Updater::arrived()
{
    QNetworkReply *reply = m_reply;
    if (!reply)
        return;
    reply->deleteLater();
    m_reply = nullptr;
    const bool asked = reply->property("asked").toBool();
    // By itself it simply tries again later
    if (reply->error() != QNetworkReply::NoError)
        return asked ? set(u"failed"_s, tr("GitHub can't be reached: %1").arg(reply->errorString())) : set({});
    const std::optional<Release> release = read(reply->readAll(), m_key);
    if (!release)
        return asked ? set(u"failed"_s, tr("The answer isn't signed by the developer of WhatsLight, so it is ignored")) : set({});
    remember(u"looked"_s, double(QDateTime::currentMSecsSinceEpoch()));
    m_release.reset();
    if (newer(release->version, QCoreApplication::applicationVersion()))
        m_release = release;
    set({});
    if (!m_release || remembered(u"told"_s).toString() == m_release->version)
        return;
    remember(u"told"_s, m_release->version);
    if (!asked)
        tell();
}

void Updater::tell()
{
    if (!Desktop::outside())
        return;
    m_note = new KNotification(u"update"_s, KNotification::Persistent, this);
    m_note->setComponentName(u"whatslight"_s);
    connect(m_note, &KNotification::xdgActivationTokenChanged, this, [note = m_note.data()] { Desktop::allow(note->xdgActivationToken()); });
    m_note->setIconName(u"net.devemperor.whatslight"_s);
    m_note->setTitle(tr("WhatsLight %1 is available").arg(m_release->version));
    m_note->setText(tr("Click here to see what is new"));
    connect(m_note->addDefaultAction(tr("What is new")), &KNotificationAction::activated, this, &Updater::newsWanted);
    connect(m_note->addAction(able() ? tr("Update") : tr("Open the download page")), &KNotificationAction::activated, this,
            [this] { able() ? update() : openPage(); });
    connect(m_note->addAction(tr("Later")), &KNotificationAction::activated, m_note, &KNotification::close);
    m_note->sendEvent();
}

void Updater::tellDone()
{
    if (!Desktop::outside())
        return;
    auto *note = new KNotification(u"update"_s, KNotification::CloseOnTimeout, this);
    note->setComponentName(u"whatslight"_s);
    connect(note, &KNotification::xdgActivationTokenChanged, this, [note] { Desktop::allow(note->xdgActivationToken()); });
    note->setIconName(u"net.devemperor.whatslight"_s);
    note->setTitle(tr("WhatsLight %1 is running").arg(QCoreApplication::applicationVersion()));
    note->setText(tr("The update is complete"));
    connect(note->addDefaultAction(tr("What is new")), &KNotificationAction::activated, this, &Updater::newsWanted);
    note->sendEvent();
}

void Updater::update()
{
    if (!m_release || !able() || (!m_state.isEmpty() && m_state != "failed"_L1))
        return;
    if (m_note)
        m_note->close();
    // Next to the program, so that it can take its place in one step
    m_file.setFileName(QFileInfo(Installation::program()).path() + u"/.whatslight-update"_s);
    if (!m_file.open(QIODevice::WriteOnly | QIODevice::Truncate))
        return set(u"failed"_s, tr("%1 can't be written: %2").arg(m_file.fileName(), m_file.errorString()));
    m_hash.reset();
    m_progress = 0;
    m_reply = get(u"/download/v%1/%2"_s.arg(m_release->version, m_release->file));
    connect(m_reply, &QNetworkReply::readyRead, this, [this] {
        const QByteArray piece = m_reply->readAll();
        m_hash.addData(piece);
        if (m_file.write(piece) != piece.size() || m_file.pos() > m_release->size)
            return m_reply->abort();
        if (const double now = double(m_file.pos()) / double(m_release->size); now - m_progress > 0.005) {
            m_progress = now;
            Q_EMIT changed();
        }
    });
    connect(m_reply, &QNetworkReply::finished, this, &Updater::loaded);
    set(u"loading"_s);
}

void Updater::loaded()
{
    QNetworkReply *reply = m_reply;
    if (!reply)
        return;
    reply->deleteLater();
    m_reply = nullptr;
    QString problem;
    if (m_file.error() != QFileDevice::NoError || !m_file.flush())
        problem = tr("%1 can't be written: %2").arg(m_file.fileName(), m_file.errorString());
    else if (reply->error() != QNetworkReply::NoError && m_file.pos() <= m_release->size)
        problem = tr("The download was interrupted: %1").arg(reply->errorString());
    else if (m_file.pos() != m_release->size || m_hash.result() != m_release->sha256)
        problem = tr("The download isn't the file the developer of WhatsLight has signed, so it was deleted");
    m_file.close();
    if (problem.isEmpty())
        problem = Installation::replace(m_file.fileName(), m_release->version);
    if (!problem.isEmpty()) {
        m_file.remove();
        return set(u"failed"_s, problem);
    }
    remember(u"updated_from"_s, QCoreApplication::applicationVersion());
    set(u"ready"_s);
    m_idle.start();
}

void Updater::restartWhenIdle()
{
    if (m_state == "ready"_L1 && !m_busy)
        restart();
}

void Updater::restart()
{
    if (m_state != "ready"_L1)
        return;
    m_idle.stop();
    Desktop::instance()->restart();
}

void Updater::cancel()
{
    if (QNetworkReply *reply = m_reply) {
        m_reply = nullptr;
        reply->disconnect(this);
        reply->abort();
        reply->deleteLater();
    }
    if (m_file.isOpen()) {
        m_file.close();
        m_file.remove();
    }
    if (m_state == "loading"_L1 || m_state == "looking"_L1)
        set({});
}

bool Updater::hidden() const
{
    return m_release && remembered(u"hidden"_s).toString() == m_release->version;
}

void Updater::hide()
{
    remember(u"hidden"_s, version());
    set({});
}

void Updater::openPage()
{
    Desktop::instance()->openUrl(home + (m_release ? u"/tag/v"_s + m_release->version : u"/latest"_s));
}
