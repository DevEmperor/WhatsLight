#include "globalkeys.h"

#include <KGlobalAccel>
#include <QAction>
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusServiceWatcher>
#include <QProcess>
#include <QStandardPaths>

using namespace Qt::StringLiterals;

namespace {
const QString serviceName = u"org.kde.kglobalaccel"_s;
const QString ownName = u"net.devemperor.whatslight"_s;
const QString keysFile = u"net.devemperor.whatslight.window.desktop"_s;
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
    const QList<std::pair<QString, QString>> keys = {
        {u"show"_s, tr("Show or hide the window")},
        {u"mute"_s, tr("Turn the microphone on or off in a call")},
        {u"accept"_s, tr("Accept a call")},
        {u"end"_s, tr("Decline or end a call")},
    };
    // The key for the window has to work while we do not run. So the desktop itself starts us for the keys, by a file
    // that comes with the package. It reads such files when it starts, this tells it about a new one.
    if (!QStandardPaths::locate(QStandardPaths::GenericDataLocation, u"kglobalaccel/"_s + keysFile).isEmpty()) {
        for (const auto &[name, text] : keys)
            handOver(name, name == "show"_L1 ? u"toggle"_s : name, text);
        return;
    }
    for (const auto &[name, text] : keys) {
        auto *action = new QAction(text, this);
        action->setObjectName(name);
        action->setProperty("componentName", ownName);
        action->setProperty("componentDisplayName", u"WhatsLight"_s);
        connect(action, &QAction::triggered, this, [this, name] { Q_EMIT pressed(name); });
        // The second call takes over what the person has chosen
        KGlobalAccel::self()->setDefaultShortcut(action, {});
        KGlobalAccel::self()->setShortcut(action, {});
    }
}

// Tells the desktop about a key of the file. Before there was one we offered the keys ourselves, which would leave a
// second WhatsLight in its settings. So that one goes, and what the person chose there moves over.
void GlobalKeys::handOver(const QString &before, const QString &name, const QString &text)
{
    const QStringList id = {keysFile, name, u"WhatsLight"_s, text};
    const auto keysIn = [](const QVariantList &answer) {
        QList<int> keys = answer.isEmpty() ? QList<int>() : qdbus_cast<QList<int>>(answer.first());
        keys.removeAll(0);
        return keys;
    };
    ask(u"doRegister"_s, {id}, {});
    ask(u"shortcut"_s, {QStringList{ownName, before, {}, {}}}, [this, before, id, keysIn](const QVariantList &old) {
        const QList<int> chosen = keysIn(old);
        ask(u"unregister"_s, {ownName, before}, {});
        if (chosen.isEmpty())
            return;
        ask(u"shortcut"_s, {id}, [this, id, chosen, keysIn](const QVariantList &now) {
            if (keysIn(now).isEmpty())
                ask(u"setForeignShortcut"_s, {id, QVariant::fromValue(chosen)}, {});
        });
    });
}

void GlobalKeys::ask(const QString &method, const QVariantList &arguments, const std::function<void(const QVariantList &)> &then)
{
    QDBusMessage message = QDBusMessage::createMethodCall(serviceName, u"/kglobalaccel"_s, u"org.kde.KGlobalAccel"_s, method);
    message.setArguments(arguments);
    message.setAutoStartService(false);
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(message), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [watcher, then] {
        watcher->deleteLater();
        if (then && !watcher->isError())
            then(watcher->reply().arguments());
    });
}

void GlobalKeys::openSettings()
{
    if (m_wanted)
        QProcess::startDetached(u"systemsettings"_s, {u"kcm_keys"_s});
}

#include "moc_globalkeys.cpp"
