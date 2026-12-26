#include "globalkeys.h"

#include <KGlobalAccel>
#include <QAction>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusPendingCall>
#include <QDBusServiceWatcher>
#include <QProcess>
#include <QStandardPaths>

using namespace Qt::StringLiterals;

namespace {
const QString serviceName = u"org.kde.kglobalaccel"_s;
const QString windowKey = u"net.devemperor.whatslight.window.desktop"_s;
}

GlobalKeys::GlobalKeys(QObject *parent)
    : QObject(parent)
{
    // The service can come after us when both start with the desktop
    auto *watcher = new QDBusServiceWatcher(serviceName, QDBusConnection::sessionBus(), QDBusServiceWatcher::WatchForOwnerChange, this);
    connect(watcher, &QDBusServiceWatcher::serviceOwnerChanged, this, [this] {
        Q_EMIT availableChanged();
        offer();
    });
}

bool GlobalKeys::available() const
{
    const QDBusConnectionInterface *bus = QDBusConnection::sessionBus().interface();
    return bus && bus->isServiceRegistered(serviceName);
}

void GlobalKeys::setWanted(bool wanted)
{
    if (wanted == m_wanted)
        return;
    m_wanted = wanted;
    Q_EMIT wantedChanged();
    offer();
}

void GlobalKeys::offer()
{
    // Asking without the service would start one on desktops that do not use it
    if (m_offered || !m_wanted || !available())
        return;
    m_offered = true;
    QList<std::pair<QString, QString>> keys = {
        {u"mute"_s, tr("Turn the microphone on or off in a call")},
        {u"accept"_s, tr("Accept a call")},
        {u"end"_s, tr("Decline or end a call")},
    };
    // The key for the window has to work while we do not run. So the desktop itself starts us for it, by a file
    // that comes with the package. It reads such files when it starts, this tells it about a new one.
    if (QStandardPaths::locate(QStandardPaths::GenericDataLocation, u"kglobalaccel/"_s + windowKey).isEmpty()) {
        keys.prepend({u"show"_s, tr("Show or hide the window")});
    } else {
        QDBusMessage tell = QDBusMessage::createMethodCall(serviceName, u"/kglobalaccel"_s, u"org.kde.KGlobalAccel"_s, u"doRegister"_s);
        tell << QStringList{windowKey, u"toggle"_s, u"WhatsLight"_s, tr("Show or hide the window")};
        QDBusConnection::sessionBus().asyncCall(tell);
    }
    for (const auto &[name, text] : keys) {
        auto *action = new QAction(text, this);
        action->setObjectName(name);
        action->setProperty("componentName", u"net.devemperor.whatslight"_s);
        action->setProperty("componentDisplayName", u"WhatsLight"_s);
        connect(action, &QAction::triggered, this, [this, name] { Q_EMIT pressed(name); });
        // The second call takes over what the person has chosen
        KGlobalAccel::self()->setDefaultShortcut(action, {});
        KGlobalAccel::self()->setShortcut(action, {});
    }
}

void GlobalKeys::openSettings()
{
    if (m_wanted)
        QProcess::startDetached(u"systemsettings"_s, {u"kcm_keys"_s});
}

#include "moc_globalkeys.cpp"
