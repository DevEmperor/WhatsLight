#include "chatsearch.h"

#include <QCryptographicHash>
#include <QDBusAbstractAdaptor>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMetaType>
#include <QImage>
#include <QPainter>
#include <QPainterPath>
#include <QProcess>
#include <QSettings>
#include <QStandardPaths>
#include <QTimer>

using namespace Qt::StringLiterals;

namespace {
// Without a file that would start WhatsLight for it: while it does not run, nothing is found
const QString serviceName = u"net.devemperor.whatslight.search"_s;
const QString objectPath = u"/search"_s;
// Between the account and the chat in the name of a match
constexpr QChar between = u'\n';

// org.kde.krunner1, see the file of that name in /usr/share/dbus-1/interfaces
struct RemoteMatch {
    QString id;
    QString text;
    QString icon;
    int category = 0;
    double relevance = 0;
    QVariantMap more;
};
struct RemoteAction {
    QString id;
    QString text;
    QString icon;
};
struct Pixels {
    int width = 0;
    int height = 0;
    int stride = 0;
    bool alpha = true;
    int bits = 8;
    int channels = 4;
    QByteArray data;
};

QDBusArgument &operator<<(QDBusArgument &out, const RemoteMatch &one)
{
    out.beginStructure();
    out << one.id << one.text << one.icon << one.category << one.relevance << one.more;
    out.endStructure();
    return out;
}
const QDBusArgument &operator>>(const QDBusArgument &in, RemoteMatch &one)
{
    in.beginStructure();
    in >> one.id >> one.text >> one.icon >> one.category >> one.relevance >> one.more;
    in.endStructure();
    return in;
}
QDBusArgument &operator<<(QDBusArgument &out, const RemoteAction &one)
{
    out.beginStructure();
    out << one.id << one.text << one.icon;
    out.endStructure();
    return out;
}
const QDBusArgument &operator>>(const QDBusArgument &in, RemoteAction &one)
{
    in.beginStructure();
    in >> one.id >> one.text >> one.icon;
    in.endStructure();
    return in;
}
QDBusArgument &operator<<(QDBusArgument &out, const Pixels &one)
{
    out.beginStructure();
    out << one.width << one.height << one.stride << one.alpha << one.bits << one.channels << one.data;
    out.endStructure();
    return out;
}
const QDBusArgument &operator>>(const QDBusArgument &in, Pixels &one)
{
    in.beginStructure();
    in >> one.width >> one.height >> one.stride >> one.alpha >> one.bits >> one.channels >> one.data;
    in.endStructure();
    return in;
}

// The photo of a chat, round as in the chat list
QVariant photo(const QString &path)
{
    constexpr int size = 96;
    const QImage image(path);
    if (image.isNull())
        return {};
    QImage round(size, size, QImage::Format_RGBA8888);
    round.fill(Qt::transparent);
    QPainter painter(&round);
    painter.setRenderHints(QPainter::Antialiasing | QPainter::SmoothPixmapTransform);
    QPainterPath circle;
    circle.addEllipse(0, 0, size, size);
    painter.setClipPath(circle);
    painter.drawImage(QRect(0, 0, size, size), image.scaled(size, size, Qt::KeepAspectRatioByExpanding, Qt::SmoothTransformation));
    painter.end();
    return QVariant::fromValue(Pixels{size, size, int(round.bytesPerLine()), true, 8, 4,
                                      QByteArray(reinterpret_cast<const char *>(round.constBits()), round.sizeInBytes())});
}

class Runner : public QDBusAbstractAdaptor
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.kde.krunner1")

public:
    explicit Runner(ChatSearch *search)
        : QDBusAbstractAdaptor(search)
        , m_search(search)
    {
    }

public Q_SLOTS:
    QList<RemoteAction> Actions()
    {
        return {{u"peek"_s, ChatSearch::tr("Read without receipt"), u"view-hidden-symbolic"_s}};
    }
    QList<RemoteMatch> Match(const QString &query, const QDBusMessage &message)
    {
        message.setDelayedReply(true);
        m_search->ask(query, message);
        return {};
    }
    void SetActivationToken(const QString &token) { qputenv("XDG_ACTIVATION_TOKEN", token.toUtf8()); }
    void Run(const QString &match, const QString &action) { m_search->open(match, action); }
    void Teardown() {}

private:
    ChatSearch *m_search;
};
} // namespace

ChatSearch::ChatSearch(QObject *parent)
    : QObject(parent)
{
    qDBusRegisterMetaType<RemoteAction>();
    qDBusRegisterMetaType<QList<RemoteAction>>();
    qDBusRegisterMetaType<RemoteMatch>();
    qDBusRegisterMetaType<QList<RemoteMatch>>();
    qDBusRegisterMetaType<Pixels>();
    new Runner(this);
}

ChatSearch::~ChatSearch()
{
    setOn(false);
}

void ChatSearch::setOn(bool on)
{
    if (on == m_on)
        return;
    m_on = on;
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (on) {
        bus.registerObject(objectPath, this, QDBusConnection::ExportAdaptors);
        bus.registerService(serviceName);
    } else {
        bus.unregisterService(serviceName);
        bus.unregisterObject(objectPath);
        const QList<int> questions = m_waiting.keys();
        for (const int question : questions)
            give(question, {});
    }
    Q_EMIT changed();
}

void ChatSearch::ask(const QString &query, const QDBusMessage &message)
{
    const int question = ++m_last;
    m_waiting.insert(question, message);
    // The menu waits for everybody it asked
    QTimer::singleShot(1000, this, [this, question] { give(question, {}); });
    Q_EMIT asked(query, question);
}

void ChatSearch::answer(int question, const QVariantList &chats)
{
    give(question, chats);
}

void ChatSearch::give(int question, const QVariantList &chats)
{
    const auto waiting = m_waiting.constFind(question);
    if (waiting == m_waiting.cend())
        return;
    const QDBusMessage message = *waiting;
    m_waiting.erase(waiting);
    QList<RemoteMatch> matches;
    for (const QVariant &entry : chats) {
        const QVariantMap chat = entry.toMap();
        const double score = chat.value(u"score"_s).toDouble();
        RemoteMatch match;
        match.id = chat.value(u"account"_s).toString() + between + chat.value(u"chat"_s).toString();
        match.text = chat.value(u"title"_s).toString();
        match.icon = u"net.devemperor.whatslight"_s;
        // The names of programs come first, unless somebody typed the whole name of a chat
        match.category = score >= 1 ? 70 : score >= 0.7 ? 50 : 30;
        match.relevance = score;
        match.more = {{u"subtext"_s, chat.value(u"text"_s)},
                      {u"category"_s, u"WhatsLight"_s},
                      {u"actions"_s, chat.value(u"unread"_s).toBool() ? QStringList{u"peek"_s} : QStringList()}};
        if (const QVariant picture = photo(chat.value(u"picture"_s).toString()); picture.isValid())
            match.more.insert(u"icon-data"_s, picture);
        matches.append(match);
    }
    QDBusConnection::sessionBus().send(message.createReply(QVariant::fromValue(matches)));
}

void ChatSearch::open(const QString &match, const QString &action)
{
    const qsizetype at = match.indexOf(between);
    if (m_on && at >= 0)
        Q_EMIT opened(match.left(at), match.mid(at + 1), action == "peek"_L1);
}

void ChatSearch::list(bool on)
{
    const QString key = u"net.devemperor.whatslightEnabled"_s;
    const QString program = QStandardPaths::findExecutable(u"kwriteconfig6"_s);
    const QString file = QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + u"/krunnerrc"_s;
    if (program.isEmpty() || QSettings(file, QSettings::IniFormat).contains(u"Plugins/"_s + key) == on)
        return;
    QStringList arguments{u"--notify"_s, u"--file"_s, u"krunnerrc"_s, u"--group"_s, u"Plugins"_s, u"--key"_s, key};
    arguments << (on ? u"true"_s : u"--delete"_s);
    QProcess::startDetached(program, arguments);
}

#include "chatsearch.moc"
