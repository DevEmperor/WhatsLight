#include "globalkeys.h"

#include <KGlobalAccel>
#include <QAction>
#include <QDBusConnection>
#include <QDBusConnectionInterface>
#include <QDBusServiceWatcher>
#include <QProcess>

using namespace Qt::StringLiterals;

namespace {
const QString serviceName = u"org.kde.kglobalaccel"_s;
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
    const std::initializer_list<std::pair<QString, QString>> keys = {
        {u"show"_s, tr("Show or hide the window")},
        {u"mute"_s, tr("Turn the microphone on or off in a call")},
        {u"accept"_s, tr("Accept a call")},
        {u"end"_s, tr("Decline or end a call")},
    };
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
