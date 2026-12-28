#include "chatwindows.h"

#include "core.h"
#include "desktop.h"
#include "pictureprovider.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QSaveFile>
#include <QScreen>
#include <QStandardPaths>
#include <QTimer>
#ifdef __GLIBC__
#include <malloc.h>
#endif

using namespace Qt::StringLiterals;

namespace {
QString fileName()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericStateLocation) + u"/whatslight/chat-window.json"_s;
}
} // namespace

ChatWindows::ChatWindows(Core *core, Desktop *desktop, bool remember, const QString &theme)
    : m_core(core)
    , m_desktop(desktop)
    , m_remember(remember)
    , m_theme(theme)
{
    if (QFile file(fileName()); remember && file.open(QIODevice::ReadOnly)) {
        const QJsonDocument saved = QJsonDocument::fromJson(file.readAll());
        m_size = QSize(saved[u"width"].toInt(), saved[u"height"].toInt());
    }
    connect(core, &Core::happened, this, &ChatWindows::happened);
}

ChatWindows::~ChatWindows()
{
    for (const One &one : std::as_const(m_windows)) {
        note(one.window);
        one.pictures->stop();
        delete one.engine;
        delete one.core;
    }
}

void ChatWindows::happened(const QString &name, const QVariantMap &data)
{
    const int pane = data.value(u"pane"_s).toInt();
    if (name == "pane_opened"_L1)
        open(pane, data);
    else if (name == "pane_closed"_L1)
        close(pane);
    else if (name == "pane_raise"_L1)
        Desktop::bring(pane ? m_windows.value(pane).window : m_desktop->window());
}

void ChatWindows::open(int pane, const QVariantMap &data)
{
    One one;
    one.account = data.value(u"account"_s).toString();
    one.chat = data.value(u"chat"_s).toString();
    one.engine = new QQmlApplicationEngine;
    // Before anything in there asks for it
    one.core = new Core(m_core, pane, one.engine);
    one.pictures = new PictureProvider;
    one.engine->addImageProvider(u"picture"_s, one.pictures);
    one.engine->setInitialProperties({{u"themeName"_s, m_theme},
                                      {u"account"_s, one.account},
                                      {u"chatId"_s, one.chat},
                                      {u"name"_s, data.value(u"title"_s)},
                                      {u"label"_s, data.value(u"label"_s)}});
    one.engine->loadFromModule("WhatsLight", "ChatWindow");
    one.window = one.engine->rootObjects().isEmpty() ? nullptr : qobject_cast<QQuickWindow *>(one.engine->rootObjects().first());
    if (!one.window) {
        one.core->send({{u"do"_s, u"close_pane"_s}});
        delete one.engine;
        delete one.core;
        return;
    }
    if (const QScreen *screen = one.window->screen(); screen && m_size.isValid())
        one.window->resize(m_size.expandedTo(one.window->minimumSize()).boundedTo(screen->availableVirtualGeometry().size()));
    m_windows.insert(pane, one);
    m_desktop->setChatWindow(one.account, one.chat, one.window);
    one.window->show();
    Desktop::bring(one.window);
}

void ChatWindows::close(int pane)
{
    const auto at = m_windows.constFind(pane);
    if (at == m_windows.cend())
        return;
    const One one = *at;
    m_windows.erase(at);
    note(one.window);
    m_desktop->setChatWindow(one.account, one.chat, nullptr);
    m_desktop->setBusy(pane, false);
    one.window->hide();
    one.pictures->stop();
    // Something in there may have asked for this, and is not done yet. What QML has goes first
    connect(one.engine, &QObject::destroyed, one.core, &QObject::deleteLater);
    one.engine->deleteLater();
#ifdef __GLIBC__
    // Gives its memory back to the system
    QTimer::singleShot(500, this, [] { malloc_trim(0); });
#endif
}

void ChatWindows::note(const QQuickWindow *window)
{
    if (window->windowStates() & (Qt::WindowMaximized | Qt::WindowFullScreen) || window->size() == m_size)
        return;
    m_size = window->size();
    if (!m_remember)
        return;
    QDir().mkpath(QFileInfo(fileName()).path());
    QSaveFile file(fileName());
    if (file.open(QIODevice::WriteOnly)) {
        file.write(QJsonDocument(QJsonObject{{u"width"_s, m_size.width()}, {u"height"_s, m_size.height()}}).toJson(QJsonDocument::Compact));
        file.commit();
    }
}
