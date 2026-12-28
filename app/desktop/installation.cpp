#include "installation.h"

#include "chatsearch.h"
#include "desktop.h"
#include "updater.h"

#include <QCoreApplication>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusMetaType>
#include <QDBusPendingCall>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QProcess>
#include <QSaveFile>
#include <QStandardPaths>
#include <QVersionNumber>
#include <cerrno>
#include <csignal>
#include <cstdio>
#include <fcntl.h>
#include <optional>
#include <unistd.h>
#include <vector>

using namespace Qt::StringLiterals;

namespace {
// The file, if it is one, and the folder with what is in it
QString image;
QString inside;
// The version that is installed, if this one is newer
std::optional<QString> older;

const QString keysFile = u"net.devemperor.whatslight.window.desktop"_s;
const QString menuFile = u"net.devemperor.whatslight.desktop"_s;

QString place() { return QDir::homePath() + u"/.local/bin/whatslight"_s; }

// The home folder may be a link, and the start of an AppImage follows it
bool inPlace()
{
    const QString there = QFileInfo(place()).canonicalFilePath();
    return !image.isEmpty() && (image == place() || (!there.isEmpty() && QFileInfo(image).canonicalFilePath() == there));
}

struct Entry {
    QString source;
    QString target;
    // KDE only trusts such an entry in the home folder if it may be executed
    bool runs = false;
    // Only there so that the desktop finds name and icon, see CMakeLists.txt
    bool hidden = false;
};

QList<Entry> entries()
{
    const QString data = QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation);
    const QString icons = data + u"/icons/hicolor/"_s;
    const QString drawings = u":/qt/qml/WhatsLight/icons/app/"_s;
    const QString menu = menuFile;
    // For a tray in one colour, see Desktop::refreshTray for the names
    const auto tray = [&](const QString &kind) {
        return Entry{drawings + kind + u".svg"_s, icons + u"symbolic/apps/net.devemperor.whatslight-"_s + kind + u".svg"_s};
    };
    return {{u":/desktop/"_s + menu, data + u"/applications/"_s + menu},
            {u":/desktop/"_s + keysFile, data + u"/applications/"_s + keysFile, false, true},
            {u":/desktop/"_s + keysFile, data + u"/kglobalaccel/"_s + keysFile},
            {u":/desktop/net.devemperor.whatslight.search.desktop"_s, data + u"/krunner/dbusplugins/"_s + menu},
            {u":/desktop/whatslight-send.desktop"_s, data + u"/kio/servicemenus/whatslight-send.desktop"_s, true},
            {u":/knotifications6/whatslight.notifyrc"_s, data + u"/knotifications6/whatslight.notifyrc"_s},
            {drawings + u"whatslight.svg"_s, icons + u"scalable/apps/net.devemperor.whatslight.svg"_s},
            tray(u"tray-symbolic"_s), tray(u"tray-unread-symbolic"_s), tray(u"tray-quiet-symbolic"_s), tray(u"tray-quiet-unread-symbolic"_s)};
}

bool isImage(const QString &path)
{
    QFile file(path);
    return file.open(QIODevice::ReadOnly) && file.read(11).mid(8) == "AI\x02";
}

QByteArray content(const QString &path)
{
    QFile file(path);
    return file.open(QIODevice::ReadOnly) ? file.readAll() : QByteArray();
}

// The process that gives this one its files: it runs the same AppImage and is where this one is, so whatever ends one
// ends both
uint holder()
{
    const QByteArray here = content(u"/proc/self/cgroup"_s);
    const QStringList numbers = QDir(u"/proc"_s).entryList(QDir::Dirs);
    for (const QString &number : numbers) {
        const uint process = number.toUInt();
        const QString folder = u"/proc/"_s + number;
        if (process == 0 || QFile::symLinkTarget(folder + u"/exe"_s) != image || content(folder + u"/cgroup"_s) != here)
            continue;
        const QFileInfoList open = QDir(folder + u"/fd"_s).entryInfoList(QDir::Files | QDir::System);
        if (std::ranges::any_of(open, [](const QFileInfo &file) { return file.symLinkTarget() == "/dev/fuse"_L1; }))
            return process;
    }
    return 0;
}

// What systemd takes for a new unit
struct Property {
    QString name;
    QDBusVariant value;
};
struct Extra {
    QString name;
    QList<Property> properties;
};

QDBusArgument &operator<<(QDBusArgument &out, const Property &one)
{
    out.beginStructure();
    out << one.name << one.value;
    out.endStructure();
    return out;
}

const QDBusArgument &operator>>(const QDBusArgument &in, Property &one)
{
    in.beginStructure();
    in >> one.name >> one.value;
    in.endStructure();
    return in;
}

QDBusArgument &operator<<(QDBusArgument &out, const Extra &one)
{
    out.beginStructure();
    out << one.name << one.properties;
    out.endStructure();
    return out;
}

const QDBusArgument &operator>>(const QDBusArgument &in, Extra &one)
{
    in.beginStructure();
    in >> one.name >> one.properties;
    in.endStructure();
    return in;
}
} // namespace

Installation::Installation(QObject *parent)
    : QObject(parent)
{
    // The first start of another version
    if (Desktop::outside() && settled() && Updater::remembered(u"settled_as"_s).toString() != QCoreApplication::applicationVersion())
        refresh();
}

void Installation::begin()
{
    const QString file = qEnvironmentVariable("APPIMAGE");
    const QString folder = qEnvironmentVariable("APPDIR");
    // A terminal may be an AppImage itself, and whatever is started in it inherits these two
    if (file.isEmpty() || folder.isEmpty()
        || !QFile::symLinkTarget(u"/proc/self/exe"_s).startsWith(QFileInfo(folder).canonicalFilePath() + u'/'))
        return;
    image = QFileInfo(file).absoluteFilePath();
    inside = folder;
    for (const char *name : {"APPIMAGE", "APPDIR", "ARGV0", "OWD"})
        qunsetenv(name);
    // See packaging/appimage/launcher.c
    if (qEnvironmentVariableIsSet("WHATSLIGHT_LIBRARY_PATH"))
        qputenv("LD_LIBRARY_PATH", qgetenv("WHATSLIGHT_LIBRARY_PATH"));
    else
        qunsetenv("LD_LIBRARY_PATH");
    qunsetenv("WHATSLIGHT_LIBRARY_PATH");
    // For the core, which starts some of the programs in the file as well
    qputenv("WHATSLIGHT_TOOLS", QFile::encodeName(inside + u"/usr/tools"_s));
    // One of the open files tells the AppImage that it is still needed. Whatever is started from here would keep it open too
    const QStringList numbers = QDir(u"/proc/self/fd"_s).entryList(QDir::Files | QDir::System);
    for (const QString &number : numbers) {
        if (const int fd = number.toInt(); fd > STDERR_FILENO)
            ::fcntl(fd, F_SETFD, FD_CLOEXEC);
    }
}

void Installation::handOver(const QStringList &arguments)
{
    if (!portable() || inPlace() || !isImage(place()) || !QFile::exists(entries().constFirst().target))
        return;
    QProcess other;
    other.start(place(), {u"--version"_s});
    const bool runs = other.waitForFinished(15'000) && other.exitStatus() == QProcess::NormalExit && other.exitCode() == 0;
    const QString version = runs ? QString::fromUtf8(other.readAllStandardOutput()).trimmed().section(u' ', -1) : QString();
    if (QVersionNumber::fromString(version) >= QVersionNumber::fromString(QCoreApplication::applicationVersion())) {
        std::vector<QByteArray> words{QFile::encodeName(place())};
        for (const QString &argument : arguments)
            words.push_back(argument.toLocal8Bit());
        std::vector<char *> list;
        for (QByteArray &word : words)
            list.push_back(word.data());
        list.push_back(nullptr);
        ::execv(list.front(), list.data());
    }
    older = version;
}

QString Installation::program()
{
    return image.isEmpty() ? QCoreApplication::applicationFilePath() : image;
}

bool Installation::portable()
{
    return !image.isEmpty();
}

// Quotes are only for paths that need them, not every file manager knows them
QString Installation::quoted(const QString &path)
{
    static const QString special = u" \t\"'\\><~|&;$*?#()`"_s;
    if (std::ranges::none_of(path, [](QChar c) { return special.contains(c); }))
        return path;
    QString text = path;
    for (const char c : {'\\', '"', '`', '$'})
        text.replace(QLatin1Char(c), u"\\"_s + QLatin1Char(c));
    // And a backslash is one of the special characters of these files as well
    return u'"' + text.replace(u'\\', u"\\\\"_s) + u'"';
}

QString Installation::tool(const QString &name)
{
    const QString own = inside + u"/usr/tools/"_s + name;
    return !inside.isEmpty() && QFile::exists(own) ? own : name;
}

void Installation::outlast()
{
    const uint process = portable() ? holder() : 0;
    if (process == 0)
        return;
    qDBusRegisterMetaType<QList<uint>>();
    qDBusRegisterMetaType<Property>();
    qDBusRegisterMetaType<QList<Property>>();
    qDBusRegisterMetaType<Extra>();
    qDBusRegisterMetaType<QList<Extra>>();
    // It ends by itself as soon as nobody needs the files any more. So systemd only wakes it, which does nothing, and
    // waits a little.
    const auto property = [](const char *name, const QVariant &value) { return Property{QString::fromLatin1(name), QDBusVariant(value)}; };
    const QList<Property> properties{property("Description", u"Files of WhatsLight"_s),
                                     property("PIDs", QVariant::fromValue(QList<uint>{process})),
                                     property("KillSignal", int(SIGCONT)),
                                     property("TimeoutStopUSec", QVariant::fromValue<qulonglong>(8'000'000)),
                                     property("CollectMode", u"inactive-or-failed"_s)};
    QDBusMessage call = QDBusMessage::createMethodCall(u"org.freedesktop.systemd1"_s, u"/org/freedesktop/systemd1"_s,
                                                       u"org.freedesktop.systemd1.Manager"_s, u"StartTransientUnit"_s);
    call << u"whatslight-files-%1.scope"_s.arg(process) << u"fail"_s << QVariant::fromValue(properties)
         << QVariant::fromValue(QList<Extra>());
    call.setAutoStartService(false);
    QDBusConnection::sessionBus().asyncCall(call);
}

void Installation::announceStart(bool on)
{
    // KWin reads these files again for every key that starts something, and for every button of a notification
    for (const QString &name : {keysFile, menuFile}) {
        QFile file(QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation) + u"/applications/"_s + name);
        if (!file.open(QIODevice::ReadWrite | QIODevice::ExistingOnly))
            continue;
        const QByteArray text = file.readAll();
        // Both are equally long, so nobody ever finds half a file
        const QByteArray yes = "\nX-KDE-StartupNotify=true \n";
        const QByteArray no = "\nX-KDE-StartupNotify=false\n";
        const qsizetype at = text.indexOf(on ? no : yes);
        const QByteArray ours = "\nExec=" + quoted(program()).toUtf8();
        if (at < 0 || !(text.contains(ours + " --toggle\n") || text.contains(ours + " %u\n")))
            continue;
        // With a new date the desktop would read all its menu entries again
        const QDateTime date = file.fileTime(QFileDevice::FileModificationTime);
        file.seek(at);
        file.write(on ? yes : no);
        file.flush();
        file.setFileTime(date, QFileDevice::FileModificationTime);
    }
}

QString Installation::folder() const
{
    return u"~/.local/bin"_s;
}

QString Installation::file() const
{
    return image.startsWith(QDir::homePath() + u'/') ? u'~' + image.sliced(QDir::homePath().size()) : image;
}

bool Installation::settled() const
{
    return inPlace() && QFile::exists(entries().constFirst().target);
}

bool Installation::outdated() const
{
    return older.has_value();
}

QString Installation::installed() const
{
    return older.value_or(QString());
}

bool Installation::write(QString *problem)
{
    const QByteArray command = "Exec=" + quoted(place()).toUtf8();
    for (const Entry &entry : entries()) {
        QByteArray text = content(entry.source);
        text.replace("Exec=whatslight", command);
        if (entry.hidden)
            text.replace("Type=Application\n", "Type=Application\nNoDisplay=true\n");
        // Only for KDE, others would not bring the window to the front without the first one. The file for the keys has both
        if (!text.contains("\nX-KDE-StartupNotify="))
            text.replace("\nStartupNotify=true\n", "\nStartupNotify=true\nX-KDE-StartupNotify=true \n");
        QDir().mkpath(QFileInfo(entry.target).path());
        QSaveFile target(entry.target);
        if (!target.open(QIODevice::WriteOnly) || target.write(text) != text.size() || !target.commit()) {
            if (problem)
                *problem = tr("%1 can't be written: %2").arg(entry.target, target.errorString());
            return false;
        }
        if (entry.runs)
            QFile::setPermissions(entry.target, QFile::permissions(entry.target) | QFileDevice::ExeOwner);
    }
    announceStart(false);
    Updater::remember(u"settled_as"_s, QCoreApplication::applicationVersion());
    ChatSearch::list(true);
    // So that links to WhatsApp find the way here. Without this program the desktop does it a little later
    QProcess::startDetached(u"/bin/sh"_s, {u"-c"_s, u"command -v update-desktop-database >/dev/null && exec update-desktop-database -q \"$1\""_s, u"sh"_s,
                                          QFileInfo(entries().constFirst().target).path()});
    return true;
}

bool Installation::settle(bool keep)
{
    m_problem.clear();
    if (!portable())
        return false;
    if (!inPlace()) {
        const QString target = place();
        const QString fresh = target + u".new"_s;
        // An older WhatsLight may go, but nothing else that has this name
        if (QFileInfo::exists(target) && !isImage(target)) {
            m_problem = tr("There is another program at %1").arg(folder() + u"/whatslight"_s);
        } else {
            QDir().mkpath(QFileInfo(target).path());
            QFile::remove(fresh);
            QFile source(image);
            if (!source.copy(fresh))
                m_problem = tr("%1 can't be written: %2").arg(target, source.errorString());
            else if (QFile::setPermissions(fresh, QFile::permissions(fresh) | QFileDevice::WriteOwner | QFileDevice::ExeOwner);
                     ::rename(QFile::encodeName(fresh).constData(), QFile::encodeName(target).constData()) != 0)
                m_problem = tr("%1 can't be written: %2").arg(target, qt_error_string(errno));
        }
        if (!m_problem.isEmpty()) {
            QFile::remove(fresh);
            Q_EMIT changed();
            return false;
        }
        const QString before = std::exchange(image, target);
        older.reset();
        if (!keep && !QFile::remove(before))
            m_problem = tr("%1 can't be deleted").arg(before);
    }
    const bool good = write(&m_problem);
    if (Desktop *desktop = Desktop::instance())
        desktop->moved();
    Q_EMIT changed();
    return good;
}

void Installation::refresh()
{
    if (settled())
        write(nullptr);
}

void Installation::leave()
{
    if (Desktop *desktop = Desktop::instance())
        desktop->setAutostart(false);
    for (const Entry &entry : entries())
        QFile::remove(entry.target);
    if (inPlace())
        QFile::remove(place());
    ChatSearch::list(false);
    Updater::remember(u"settled_as"_s, {});
    Q_EMIT changed();
}

bool Installation::shouldAsk()
{
    if (!portable() || settled() || !Desktop::outside())
        return false;
    const bool asked = Updater::remembered(u"asked_to_settle"_s).toBool();
    Updater::remember(u"asked_to_settle"_s, true);
    return outdated() || !asked;
}

QString Installation::replace(const QString &file, const QString &version)
{
    QFile::setPermissions(file, QFile::permissions(image) | QFileDevice::ReadOwner | QFileDevice::WriteOwner | QFileDevice::ExeOwner);
    QProcess trial;
    trial.start(file, {u"--version"_s});
    if (!trial.waitForFinished(30'000) || trial.exitStatus() != QProcess::NormalExit || trial.exitCode() != 0
        || !QString::fromUtf8(trial.readAllStandardOutput()).contains(version))
        return tr("The new version doesn't start on this computer. %1")
            .arg(QString::fromUtf8(trial.readAllStandardError()).trimmed().section(u'\n', -1).left(300))
            .trimmed();
    if (::rename(QFile::encodeName(file).constData(), QFile::encodeName(image).constData()) != 0)
        return tr("%1 can't be replaced: %2").arg(image, qt_error_string(errno));
    return {};
}
