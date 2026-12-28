#include "traymenu.h"

#include "desktop.h"

#include <QFile>
#include <QGuiApplication>
#include <QIcon>
#include <QPainter>
#include <QStyleHints>
#include <QSvgRenderer>

using namespace Qt::StringLiterals;

namespace {
// A single "&" would underline the next letter, and a long name would make the whole menu wide
QString plain(QString name)
{
    if (name.size() > 40)
        name = name.left(39).trimmed() + u'…';
    return name.replace(u'&', u"&&"_s);
}
}

TrayMenu::TrayMenu(Desktop *desktop)
    : m_desktop(desktop)
{
    const auto page = [this](QAction *action, const QString &name) {
        connect(action, &QAction::triggered, m_desktop, [this, name] {
            m_desktop->allowTray();
            m_desktop->raise();
            Q_EMIT m_desktop->pageRequested(name);
        });
    };
    const auto key = [this](QAction *action, const QString &name) {
        connect(action, &QAction::triggered, m_desktop, [this, name] { Q_EMIT m_desktop->callKeyPressed(name); });
    };

    connect(add(this, u"app/tray-symbolic"_s, tr("Open WhatsLight")), &QAction::triggered, m_desktop, [this] {
        m_desktop->allowTray();
        m_desktop->raise();
    });
    addSeparator();

    key(m_accept = add(this, u"call-filled"_s, tr("Accept call")), u"accept"_s);
    key(m_mute = add(this, {}, {}), u"mute"_s);
    key(m_end = add(this, u"call-end"_s, {}), u"end"_s);
    m_afterCall = addSeparator();

    page(m_newChat = add(this, u"new-chat"_s, tr("New chat")), u"new-chat"_s);
    m_recent = addMenu(tr("Recent chats"));
    m_recent->menuAction()->setProperty("drawing", u"history"_s);
    page(m_calls = add(this, u"call"_s, tr("Calls")), u"calls"_s);
    page(m_status = add(this, u"status"_s, tr("Status")), u"status"_s);
    page(m_markRead = add(this, u"mail-read"_s, tr("Mark all chats as read")), u"mark-read"_s);
    addSeparator();

    m_quiet = addMenu(tr("Do not disturb"));
    m_quiet->menuAction()->setProperty("drawing", u"do-not-disturb"_s);
    m_loud = add(this, u"notifications"_s, tr("Turn off do not disturb"));
    const auto silence = [this](QAction *action, const QString &length) {
        connect(action, &QAction::triggered, m_desktop, [this, length] { Q_EMIT m_desktop->quietRequested(length); });
    };
    silence(m_loud, {});
    silence(add(m_quiet, u"timer"_s, tr("For 1 hour")), u"hour"_s);
    silence(add(m_quiet, u"schedule"_s, tr("Until tomorrow")), u"tomorrow"_s);
    silence(add(m_quiet, u"do-not-disturb"_s, tr("Until you turn it off")), u"always"_s);
    m_lock = add(this, u"lock"_s, tr("Lock"));
    connect(m_lock, &QAction::triggered, m_desktop, &Desktop::lockRequested);
    page(add(this, u"settings"_s, tr("Settings")), u"settings"_s);
    addSeparator();
    connect(add(this, u"close"_s, tr("Quit")), &QAction::triggered, m_desktop, &Desktop::quitRequested);

    const auto paint = [this] {
        const QList<QAction *> all = findChildren<QAction *>();
        for (QAction *action : all)
            draw(action);
    };
    paint();
    connect(qGuiApp->styleHints(), &QStyleHints::colorSchemeChanged, this, paint);
}

QAction *TrayMenu::add(QMenu *menu, const QString &drawing, const QString &text)
{
    QAction *action = menu->addAction(text);
    action->setProperty("drawing", drawing);
    return action;
}

void TrayMenu::draw(QAction *action) const
{
    const QString drawing = action->property("drawing").toString();
    if (drawing.isEmpty())
        return;
    QFile file(u":/qt/qml/WhatsLight/icons/"_s + drawing + u".svg"_s);
    if (!file.open(QIODevice::ReadOnly))
        return;
    const QByteArray colour = qGuiApp->styleHints()->colorScheme() == Qt::ColorScheme::Dark ? "#fcfcfc" : "#232629";
    QByteArray text = file.readAll();
    // The signs of the tray name the colour of the text. The others are black, those of Google without saying so, and they
    // leave more room around them
    if (text.contains("currentColor"))
        text.replace("currentColor", colour);
    else
        text.replace("\"#000\"", '"' + colour + '"').replace("viewBox=\"0 0 24 24\"", "viewBox=\"1 1 22 22\" fill=\"" + colour + '"');
    QSvgRenderer renderer(text);
    QIcon icon;
    for (const int size : {16, 20, 22, 24, 32, 48}) {
        QPixmap picture(size, size);
        picture.fill(Qt::transparent);
        QPainter painter(&picture);
        renderer.render(&painter);
        painter.end();
        icon.addPixmap(picture);
    }
    action->setIcon(icon);
    // Some desktops leave them out otherwise
    action->setIconVisibleInMenu(true);
}

void TrayMenu::refresh(const QVariantMap &state, bool quiet)
{
    const bool linked = state.value(u"linked"_s).toBool();
    const bool locked = state.value(u"locked"_s).toBool();
    const QString call = state.value(u"call"_s).toString();
    m_accept->setVisible(call == "incoming"_L1);
    m_mute->setVisible(call == "running"_L1 || call == "muted"_L1);
    m_mute->setText(call == "muted"_L1 ? tr("Turn microphone on") : tr("Turn microphone off"));
    m_mute->setProperty("drawing", call == "muted"_L1 ? u"mic"_s : u"mic-off"_s);
    if (m_mute->isVisible())
        draw(m_mute);
    m_end->setVisible(!call.isEmpty());
    m_end->setText(call == "incoming"_L1 ? tr("Decline call") : tr("Hang up"));
    m_afterCall->setVisible(!call.isEmpty());

    for (QAction *action : {m_newChat, m_calls, m_status})
        action->setVisible(linked);
    m_markRead->setVisible(linked && !locked && state.value(u"unread"_s).toBool());
    m_quiet->menuAction()->setVisible(!quiet);
    m_loud->setVisible(quiet);
    m_lock->setVisible(state.value(u"lockable"_s).toBool() && !locked);
    showAccounts(state.value(u"accounts"_s).toList());
    showRecent(locked ? QVariantList() : state.value(u"recent"_s).toList());
}

void TrayMenu::showAccounts(const QVariantList &accounts)
{
    if (accounts == m_accounts)
        return;
    m_accounts = accounts;
    for (const QPointer<QAction> &action : std::exchange(m_accountActions, {}))
        delete action;
    if (accounts.size() < 2)
        return;
    const auto insert = [this](QAction *action) {
        insertAction(m_newChat, action);
        m_accountActions += action;
    };
    for (const QVariant &entry : accounts) {
        const QVariantMap account = entry.toMap();
        const QString phone = account.value(u"phone"_s).toString();
        QString name = account.value(u"name"_s, phone).toString();
        if (name.isEmpty())
            name = phone.isEmpty() ? tr("New account") : phone;
        name = plain(name);
        const int messages = account.value(u"messages"_s).toInt();
        auto *action = new QAction(messages > 0 ? tr("%1 (%2)").arg(name).arg(messages) : name, this);
        action->setCheckable(true);
        action->setChecked(account.value(u"shown"_s).toBool());
        connect(action, &QAction::triggered, m_desktop,
                [this, id = account.value(u"id"_s).toString()] { Q_EMIT m_desktop->accountRequested(id); });
        insert(action);
    }
    auto *line = new QAction(this);
    line->setSeparator(true);
    insert(line);
}

void TrayMenu::showRecent(const QVariantList &chats)
{
    m_recent->menuAction()->setVisible(!chats.isEmpty());
    if (chats == m_chats)
        return;
    m_chats = chats;
    m_recent->clear();
    for (const QVariant &entry : chats) {
        const QVariantMap chat = entry.toMap();
        const int unread = chat.value(u"unread"_s).toInt();
        const QString name = plain(chat.value(u"title"_s).toString());
        QAction *action = add(m_recent, chat.value(u"group"_s).toBool() ? u"group"_s : u"person"_s,
                              unread > 0 ? tr("%1 (%2)").arg(name).arg(unread) : name);
        draw(action);
        connect(action, &QAction::triggered, m_desktop, [this, id = chat.value(u"id"_s).toString()] {
            m_desktop->allowTray();
            m_desktop->raise();
            Q_EMIT m_desktop->openChat({}, id, {});
        });
    }
}

#include "moc_traymenu.cpp"
