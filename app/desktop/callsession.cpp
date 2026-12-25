#include "callsession.h"

#include <QCoreApplication>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QDBusVariant>
#include <QGuiApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QTemporaryFile>
#include <QWindow>

using namespace Qt::StringLiterals;

namespace {
constexpr auto portal = "org.freedesktop.portal.Desktop"_L1;
constexpr auto screenSaver = "org.freedesktop.ScreenSaver"_L1;
constexpr auto player = "org.mpris.MediaPlayer2.Player"_L1;

QDBusMessage message(const QString &service, const QString &path, const QString &interface, const QString &method,
                     const QVariantList &arguments = {})
{
    QDBusMessage call = QDBusMessage::createMethodCall(service, path, interface, method);
    call.setArguments(arguments);
    return call;
}

void send(const QDBusMessage &call)
{
    QDBusConnection::sessionBus().asyncCall(call);
}

// Runs `answered` with the reply. It belongs to `parent` and is dropped with it.
template<typename Answered>
void ask(QObject *parent, const QDBusMessage &call, Answered answered)
{
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(call), parent);
    QObject::connect(watcher, &QDBusPendingCallWatcher::finished, parent, [watcher, answered] {
        answered(watcher->reply());
        watcher->deleteLater();
    });
}

QDBusMessage playbackStatus(const QString &name)
{
    return message(name, u"/org/mpris/MediaPlayer2"_s, u"org.freedesktop.DBus.Properties"_s, u"Get"_s,
                   {QString(player), u"PlaybackStatus"_s});
}

QString statusIn(const QDBusMessage &reply)
{
    if (reply.type() != QDBusMessage::ReplyMessage || reply.arguments().isEmpty())
        return {};
    return reply.arguments().constFirst().value<QDBusVariant>().variant().toString();
}
} // namespace

CallSession::~CallSession()
{
    // Nobody is left to wait for answers
    for (const QString &name : std::as_const(m_players))
        send(message(name, u"/org/mpris/MediaPlayer2"_s, player, u"Play"_s));
    sleepAgain();
}

void CallSession::start(bool screenOn, bool pauseMusic)
{
    if (!m_running || m_screenOn != screenOn) {
        sleepAgain();
        ++m_turn;
        m_running = true;
        m_screenOn = screenOn;
        stayAwake(screenOn);
    }
    if (pauseMusic && !m_paused) {
        m_paused = true;
        pausePlayers();
    }
}

void CallSession::end()
{
    if (!m_running)
        return;
    ++m_turn;
    m_running = false;
    sleepAgain();
    resumePlayers();
    m_paused = false;
}

void CallSession::stayAwake(bool screenOn)
{
    // 4 is "do not suspend", 8 is "keep the screen on"
    const uint flags = screenOn ? 12 : 4;
    const QVariantMap options{{u"reason"_s, tr("Call in progress")}};
    ask(this,
        message(portal, u"/org/freedesktop/portal/desktop"_s, u"org.freedesktop.portal.Inhibit"_s, u"Inhibit"_s,
                {QString(), flags, options}),
        [this, screenOn, turn = m_turn](const QDBusPendingReply<QDBusObjectPath> &reply) {
            if (reply.isValid()) {
                m_request = reply.value().path();
                if (turn != m_turn)
                    sleepAgain();
                return;
            }
            // Without a portal only the screen can be asked for, which is enough where that leads to sleep
            if (!screenOn || turn != m_turn)
                return;
            ask(this,
                message(screenSaver, u"/org/freedesktop/ScreenSaver"_s, screenSaver, u"Inhibit"_s,
                        {QCoreApplication::applicationName(), tr("Call in progress")}),
                [this, turn](const QDBusPendingReply<uint> &reply) {
                    if (!reply.isValid())
                        return;
                    m_cookie = reply.value();
                    if (turn != m_turn)
                        sleepAgain();
                });
        });
}

void CallSession::sleepAgain()
{
    if (!m_request.isEmpty())
        send(message(portal, std::exchange(m_request, {}), u"org.freedesktop.portal.Request"_s, u"Close"_s));
    if (m_cookie)
        send(message(screenSaver, u"/org/freedesktop/ScreenSaver"_s, screenSaver, u"UnInhibit"_s, {std::exchange(m_cookie, 0)}));
}

void CallSession::pausePlayers()
{
    const auto listed = [this, turn = m_turn](const QDBusPendingReply<QStringList> &reply) {
        const QStringList names = reply.isValid() ? reply.value() : QStringList();
        for (const QString &name : names) {
            if (!name.startsWith("org.mpris.MediaPlayer2."_L1) || name.startsWith("org.mpris.MediaPlayer2.whatslight"_L1))
                continue;
            ask(this, playbackStatus(name), [this, turn, name](const QDBusMessage &reply) {
                if (turn != m_turn || statusIn(reply) != "Playing"_L1)
                    return;
                m_players += name;
                send(message(name, u"/org/mpris/MediaPlayer2"_s, player, u"Pause"_s));
            });
        }
    };
    ask(this, message(u"org.freedesktop.DBus"_s, u"/"_s, u"org.freedesktop.DBus"_s, u"ListNames"_s), listed);
}

void CallSession::resumePlayers()
{
    // Somebody may have closed or started them meanwhile
    for (const QString &name : std::exchange(m_players, {})) {
        ask(this, playbackStatus(name), [name](const QDBusMessage &reply) {
            if (statusIn(reply) == "Paused"_L1)
                send(message(name, u"/org/mpris/MediaPlayer2"_s, player, u"Play"_s));
        });
    }
}

void CallSession::keepAbove(QWindow *window, bool on)
{
    if (!window)
        return;
    if (!QGuiApplication::platformName().startsWith("wayland"_L1)) {
        window->setFlag(Qt::WindowStaysOnTopHint, on);
        return;
    }
    // A name is anybody's choice, so it goes into the script as a quoted text
    const QByteArray title = QJsonDocument(QJsonArray{window->title()}).toJson(QJsonDocument::Compact);
    const QByteArray script = "for (const window of workspace.windowList())\n"
                              "    if (window.pid === " + QByteArray::number(QCoreApplication::applicationPid())
        + " && window.caption.startsWith(" + title + "[0]))\n        window.keepAbove = " + (on ? "true" : "false") + ";\n";
    auto *file = new QTemporaryFile(QCoreApplication::instance());
    if (!file->open() || file->write(script) != script.size() || !file->flush()) {
        delete file;
        return;
    }
    const QString kwin = u"org.kde.KWin"_s;
    const QString scripting = u"org.kde.kwin.Scripting"_s;
    const QString name = u"net.devemperor.whatslight.above"_s;
    send(message(kwin, u"/Scripting"_s, scripting, u"unloadScript"_s, {name}));
    ask(file, message(kwin, u"/Scripting"_s, scripting, u"loadScript"_s, {file->fileName(), name}),
        [=](const QDBusPendingReply<int> &reply) {
            if (!reply.isValid() || reply.value() < 0)
                return file->deleteLater();
            const QString path = u"/Scripting/Script%1"_s.arg(reply.value());
            ask(file, message(kwin, path, u"org.kde.kwin.Script"_s, u"run"_s), [=](const QDBusMessage &) {
                send(message(kwin, u"/Scripting"_s, scripting, u"unloadScript"_s, {name}));
                file->deleteLater();
            });
        });
}
