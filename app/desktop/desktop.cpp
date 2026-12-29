#include "desktop.h"

#include "callsession.h"
#include "core.h"
#include "installation.h"
#include "messagetext.h"
#include "outbox.h"
#include "savings.h"
#include "traymenu.h"
#include "words.h"

#include <KNotification>
#include <KNotificationReplyAction>
#include <KStatusNotifierItem>
#include <KWindowSystem>
#include <QAction>
#include <QAudioOutput>
#include <QClipboard>
#include <QCoreApplication>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusReply>
#include <QDateTime>
#include <QDesktopServices>
#include <QDir>
#include <QFileInfo>
#include <QGuiApplication>
#include <QIcon>
#include <QImageReader>
#include <QJSEngine>
#include <QLocale>
#include <QMediaPlayer>
#include <QMenu>
#include <QMimeData>
#include <QMimeDatabase>
#include <QPainter>
#include <QPixmapCache>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QSoundEffect>
#include <QStandardPaths>
#include <QStyleHints>
#include <QSvgRenderer>
#include <QThreadPool>
#include <QTimer>
#include <QWindow>
#include <unicode/uloc.h>
#ifdef __GLIBC__
#include <malloc.h>
#endif

using namespace Qt::StringLiterals;

namespace {
Desktop *theDesktop = nullptr;

QString autostartFile()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation)
        + u"/autostart/net.devemperor.whatslight.desktop"_s;
}

} // namespace

Desktop::Desktop(QObject *parent)
    : QObject(parent)
{
    theDesktop = this;
    connect(qGuiApp->styleHints(), &QStyleHints::colorSchemeChanged, this, &Desktop::refreshTray);
    QAccessible::installActivationObserver(this);
    Outbox::clear();
}

Desktop::~Desktop()
{
    QAccessible::removeActivationObserver(this);
    if (m_call)
        m_call->close();
    theDesktop = nullptr;
}

Desktop *Desktop::create(QQmlEngine *, QJSEngine *)
{
    QJSEngine::setObjectOwnership(theDesktop, QJSEngine::CppOwnership);
    return theDesktop;
}

bool Desktop::outside()
{
    return theDesktop && theDesktop->m_outside;
}

void Desktop::setWindow(QWindow *window)
{
    m_window = window;
}

void Desktop::setChatWindow(const QString &account, const QString &chat, QWindow *window)
{
    if (window)
        m_chatWindows.insert({account, chat}, window);
    else
        m_chatWindows.remove({account, chat});
}

bool Desktop::hasWindow(const QString &account, const QString &chat) const
{
    return m_chatWindows.contains({account, chat});
}

bool Desktop::raiseChat(const QString &account, const QString &chat)
{
    for (auto it = m_chatWindows.cbegin(); it != m_chatWindows.cend(); ++it) {
        if (it.key().second == chat && (account.isEmpty() || it.key().first == account) && *it) {
            bring(*it);
            return true;
        }
    }
    return false;
}

void Desktop::handOver(const QString &account, const QString &chat, const QString &what, const QVariantMap &data)
{
    // Objects of a script belong to its window and mean nothing in another one
    Q_EMIT handedOver(account, chat, what, Core::plain(data).toMap());
}

void Desktop::setBusy(int pane, bool busy)
{
    const bool before = this->busy();
    if (busy)
        m_busy.insert(pane);
    else
        m_busy.remove(pane);
    if (before != this->busy())
        Q_EMIT busyChanged();
}

QString Desktop::version() const
{
    return QCoreApplication::applicationVersion();
}

QString Desktop::language()
{
    return Words::language();
}

QVariantList Desktop::languages()
{
    return Words::languages();
}

bool Desktop::autostart() const
{
    return QFileInfo::exists(autostartFile());
}

void Desktop::setAutostart(bool on)
{
    if (!m_outside || on == autostart())
        return;
    if (on)
        writeAutostart(true);
    else
        QFile::remove(autostartFile());
    Q_EMIT autostartChanged();
}

bool Desktop::startsHidden() const
{
    QFile file(autostartFile());
    return file.open(QIODevice::ReadOnly) && file.readAll().contains("--hidden");
}

void Desktop::setStartsHidden(bool hidden)
{
    if (!m_outside || !autostart() || hidden == startsHidden())
        return;
    writeAutostart(hidden);
    Q_EMIT autostartChanged();
}

void Desktop::writeAutostart(bool hidden)
{
    QDir().mkpath(QFileInfo(autostartFile()).path());
    QFile file(autostartFile());
    if (!file.open(QIODevice::WriteOnly))
        return;
    // A package puts it where every program is found, the AppImage has to say where it is
    const QString program = Installation::portable() ? Installation::quoted(Installation::program()) : u"whatslight"_s;
    file.write("[Desktop Entry]\nType=Application\nName=WhatsLight\nIcon=net.devemperor.whatslight\nExec=" + program.toUtf8());
    file.write(hidden ? " --hidden\n" : "\n");
    file.write("X-GNOME-Autostart-enabled=true\n");
}

void Desktop::moved()
{
    if (m_outside && autostart())
        writeAutostart(startsHidden());
    // The desktop may know the name of the icon now
    refreshTray();
}

Desktop *Desktop::instance()
{
    return theDesktop;
}

void Desktop::showTray(bool on)
{
    if (!m_outside || on == hasTray())
        return;
    if (on) {
        m_tray = new KStatusNotifierItem(u"whatslight"_s, this);
        m_tray->setCategory(KStatusNotifierItem::Communications);
        m_tray->setTitle(u"WhatsLight"_s);
        m_tray->setStatus(KStatusNotifierItem::Active);
        m_tray->setStandardActionsEnabled(false);
        // The tray deletes its menu
        m_trayMenu = new TrayMenu(this);
        m_trayMenu->refresh(m_menu, m_quiet);
        m_tray->setContextMenu(m_trayMenu);
        connect(m_tray, &KStatusNotifierItem::activateRequested, this, [this] {
            allowTray();
            Q_EMIT toggleRequested();
        });
        refreshTray();
    } else {
        delete std::exchange(m_tray, nullptr);
    }
    Q_EMIT trayChanged();
}

void Desktop::setUnread(int chats, int messages)
{
    if (m_unread == messages && !m_tray)
        return;
    m_unread = messages;
    m_unreadChats = chats;
    if (!m_outside)
        return;
    qGuiApp->setBadgeNumber(messages);
    refreshToolTip();
}

void Desktop::refreshToolTip()
{
    if (!m_tray)
        return;
    QString unread = m_unread == 0 ? tr("No unread messages") : tr("%n unread messages", "1 unread message", m_unread);
    if (m_unread > 1)
        unread += u" · "_s + tr("%n chats", "1 chat", m_unreadChats);
    m_tray->setToolTip(u"net.devemperor.whatslight"_s, u"WhatsLight"_s, m_quiet ? tr("Do not disturb. %1").arg(unread) : unread);
}

void Desktop::setMenu(const QVariantMap &menu)
{
    if (menu == m_menu)
        return;
    m_menu = menu;
    if (m_trayMenu)
        m_trayMenu->refresh(m_menu, m_quiet);
    Q_EMIT menuChanged();
}

QMenu *Desktop::trayMenu() const
{
    return m_trayMenu;
}

void Desktop::setPlainTray(bool plain)
{
    if (m_plainTray == plain)
        return;
    m_plainTray = plain;
    refreshTray();
    Q_EMIT trayChanged();
}

void Desktop::setTrayDot(bool dot)
{
    if (m_trayDot == dot)
        return;
    m_trayDot = dot;
    refreshTray();
    Q_EMIT trayChanged();
}

void Desktop::setQuiet(bool quiet)
{
    if (m_quiet == quiet)
        return;
    m_quiet = quiet;
    if (m_trayMenu)
        m_trayMenu->refresh(m_menu, m_quiet);
    refreshTray();
    refreshToolTip();
    Q_EMIT trayChanged();
}

// A moon instead of the receiver says that nobody wants to be disturbed. The dot has its place beside either of them.
void Desktop::refreshTray()
{
    if (!m_tray)
        return;
    QIcon icon;
    const QString drawings = u":/qt/qml/WhatsLight/icons/app/"_s;
    const QString kind = m_quiet ? u"tray-quiet"_s : u"tray"_s;
    if (m_plainTray) {
        // The desktop knows the colour of its panel and paints an icon of that kind in it. Plasma keeps what it painted
        // until the next login, by the name alone. So another drawing needs another name.
        const QString drawing = kind + (m_trayDot ? u"-unread-symbolic"_s : u"-symbolic"_s);
        const QString name = u"net.devemperor.whatslight-"_s + drawing;
        if (QIcon::hasThemeIcon(name)) {
            m_tray->setIconByName(name);
            return;
        }
        // Not installed: in the colour of the text
        QFile file(drawings + drawing + u".svg"_s);
        if (!file.open(QIODevice::ReadOnly))
            return;
        const bool dark = qGuiApp->styleHints()->colorScheme() == Qt::ColorScheme::Dark;
        QSvgRenderer renderer(file.readAll().replace("currentColor", dark ? "#fcfcfc" : "#232629"));
        for (const int size : {22, 32, 44, 64}) {
            QPixmap picture(size, size);
            picture.fill(Qt::transparent);
            QPainter painter(&picture);
            renderer.render(&painter);
            painter.end();
            icon.addPixmap(picture);
        }
        m_tray->setIconByPixmap(icon);
        return;
    }
    for (const int size : {22, 32, 44, 64}) {
        QPixmap picture = QIcon(drawings + kind + u".svg"_s).pixmap(QSize(size, size), 1.0);
        if (m_trayDot) {
            QPainter painter(&picture);
            painter.setRenderHint(QPainter::Antialiasing);
            const double dot = size * 0.42;
            const QRectF circle(size - dot, 0, dot, dot);
            painter.setPen(Qt::NoPen);
            // The gap around it only gets free if it is filled
            painter.setBrush(Qt::black);
            painter.setCompositionMode(QPainter::CompositionMode_Clear);
            painter.drawEllipse(circle.adjusted(-size * 0.05, -size * 0.05, size * 0.05, size * 0.05));
            painter.setCompositionMode(QPainter::CompositionMode_SourceOver);
            painter.setBrush(QColor(0xea, 0x00, 0x38));
            painter.drawEllipse(circle);
        }
        icon.addPixmap(picture);
    }
    m_tray->setIconByPixmap(icon);
}

void Desktop::notify(const QVariantMap &data)
{
    if (!m_outside)
        return;
    const QString account = data.value(u"account"_s).toString();
    const QString chat = data.value(u"chat"_s).toString();
    const QString message = data.value(u"message"_s).toString();
    // One for every message. The desktop only changes the text of one it has already shown, and nobody would see that.
    const bool stays = data.value(u"stays"_s).toBool();
    auto *notification = new KNotification(u"message"_s, stays ? KNotification::Persistent : KNotification::CloseOnTimeout, this);
    notification->setComponentName(u"whatslight"_s);
    connect(notification, &KNotification::xdgActivationTokenChanged, this, [notification] { allow(notification->xdgActivationToken()); });
    // What it is about, if that is not simply the chat. It closes together with others about the same.
    const QString about = data.value(u"about"_s, chat).toString();
    QList<QPointer<KNotification>> &shown = m_notifications[{account, about}];
    shown.removeIf([](const QPointer<KNotification> &one) { return !one; });
    if (shown.size() >= 50)
        shown.takeFirst()->close();
    shown += notification;
    // Plasma shows it beside the name of the app
    if (const QString label = data.value(u"label"_s).toString(); !label.isEmpty())
        notification->setHint(u"x-kde-origin-name"_s, label);
    notification->setTitle(data.value(u"title"_s).toString());
    notification->setText(data.value(u"body"_s).toString().toHtmlEscaped());
    notification->setIconName(u"net.devemperor.whatslight"_s);
    if (const QString picture = data.value(u"picture"_s).toString(); !picture.isEmpty()) {
        QImageReader reader(picture);
        reader.setDecideFormatFromContent(true);
        reader.setScaledSize({96, 96});
        notification->setPixmap(QPixmap::fromImage(reader.read()));
    }
    connect(notification->addDefaultAction(tr("Open")), &KNotificationAction::activated, this,
            [this, account, chat, message] { Q_EMIT openChat(account, chat, message); });
    if (!chat.isEmpty() && about == chat) {
        connect(notification->addAction(tr("Mark as read")), &KNotificationAction::activated, this,
                [this, account, chat] { Q_EMIT markRead(account, chat); });
    }
    const QVariantList buttons = data.value(u"buttons"_s).toList();
    for (const QVariant &entry : buttons) {
        const QVariantMap button = entry.toMap();
        connect(notification->addAction(button.value(u"text"_s).toString()), &KNotificationAction::activated, this,
                [this, account, chat, message, name = button.value(u"name"_s).toString()] {
                    Q_EMIT notificationAction(account, chat, message, name);
                });
    }
    if (data.value(u"reply"_s).toBool()) {
        auto answer = std::make_unique<KNotificationReplyAction>(tr("Reply"));
        answer->setPlaceholderText(tr("Type a message"));
        connect(answer.get(), &KNotificationReplyAction::replied, this,
                [this, account, chat](const QString &text) { Q_EMIT reply(account, chat, text); });
        notification->setReplyAction(std::move(answer));
    }
    notification->sendEvent();
    playUnlessQuiet(data.value(u"tone"_s).toString());
}

// The desktop only silences the sounds it plays itself, so it gets asked whether nobody wants to be disturbed
void Desktop::playUnlessQuiet(const QString &sound)
{
    QDBusMessage call = QDBusMessage::createMethodCall(u"org.freedesktop.Notifications"_s, u"/org/freedesktop/Notifications"_s,
                                                       u"org.freedesktop.DBus.Properties"_s, u"Get"_s);
    call << u"org.freedesktop.Notifications"_s << u"Inhibited"_s;
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(call, 1000), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this, sound, watcher] {
        // Not every desktop knows the property
        const QDBusReply<QVariant> inhibited = watcher->reply();
        if (!inhibited.isValid() || !inhibited.value().toBool())
            play(sound);
        watcher->deleteLater();
    });
}

void Desktop::closeNotification(const QString &account, const QString &chat)
{
    const auto close = [this](const QPair<QString, QString> &key) {
        const auto shown = m_notifications.take(key);
        for (const QPointer<KNotification> &notification : shown) {
            if (notification)
                notification->close();
        }
    };
    if (!chat.isEmpty())
        return close({account, chat});
    const auto keys = m_notifications.keys();
    for (const auto &key : keys) {
        if (key.first == account)
            close(key);
    }
}

void Desktop::announceCall(const QVariantMap &data)
{
    if (!m_outside || !data.value(u"notify"_s).toBool())
        return;
    closeCall();
    m_call = new KNotification(u"call"_s, KNotification::Persistent, this);
    m_call->setComponentName(u"whatslight"_s);
    connect(m_call, &KNotification::xdgActivationTokenChanged, this, [call = m_call.data()] { allow(call->xdgActivationToken()); });
    m_call->setTitle(data.value(u"title"_s).toString());
    m_call->setText(data.value(u"body"_s).toString().toHtmlEscaped());
    m_call->setIconName(u"net.devemperor.whatslight"_s);
    m_call->setUrgency(KNotification::CriticalUrgency);
    if (const QString label = data.value(u"label"_s).toString(); !label.isEmpty())
        m_call->setHint(u"x-kde-origin-name"_s, label);
    if (const QString picture = data.value(u"picture"_s).toString(); !picture.isEmpty())
        m_call->setPixmap(QPixmap(picture));
    connect(m_call->addDefaultAction(tr("Open")), &KNotificationAction::activated, this, &Desktop::raise);
    connect(m_call->addAction(tr("Accept")), &KNotificationAction::activated, this, &Desktop::answerCall);
    connect(m_call->addAction(tr("Decline")), &KNotificationAction::activated, this, &Desktop::declineCall);
    m_call->sendEvent();
}

void Desktop::closeCall()
{
    if (m_call)
        m_call->close();
}

void Desktop::callRunning(bool running, bool screenOn, bool pauseMusic)
{
    if (!m_outside)
        return;
    if (!m_session)
        m_session = new CallSession(this);
    if (running)
        m_session->start(screenOn, pauseMusic);
    else
        m_session->end();
}

void Desktop::keepAbove(QWindow *window, bool on)
{
    CallSession::keepAbove(window, on);
}

void Desktop::play(const QString &sound)
{
    if (!m_outside || sound.isEmpty() || sound == "none"_L1)
        return;
    if (sound.startsWith(u'/')) {
        if (!m_player) {
            m_player = new QMediaPlayer(this);
            m_player->setAudioOutput(new QAudioOutput(m_player));
        }
        // Otherwise the same file does not start again
        m_player->setSource({});
        m_player->setSource(QUrl::fromLocalFile(sound));
        m_player->play();
        return;
    }
    QSoundEffect *&effect = m_sounds[sound];
    if (!effect) {
        effect = new QSoundEffect(this);
        effect->setSource(QUrl(u"qrc:/qt/qml/WhatsLight/sounds/%1.wav"_s.arg(sound)));
    }
    effect->play();
}

void Desktop::setTone(const QString &tone)
{
    if (m_tone == tone || !m_outside)
        return;
    if (QSoundEffect *old = m_sounds.value(m_tone))
        old->stop();
    m_tone = tone;
    if (tone.isEmpty())
        return;
    play(tone);
    m_sounds[tone]->setLoopCount(QSoundEffect::Infinite);
}

void Desktop::copy(const QString &text)
{
    QGuiApplication::clipboard()->setText(text);
}

bool Desktop::copySelection()
{
    const QString text = MessageText::selectedText();
    if (text.isEmpty())
        return false;
    copy(text);
    return true;
}

QString Desktop::selection() const
{
    return MessageText::selectedText();
}

void Desktop::clearSelection()
{
    MessageText::clearSelection();
}

void Desktop::copyPicture(const QString &path)
{
    QImageReader reader(path);
    reader.setAutoTransform(true);
    reader.setDecideFormatFromContent(true);
    if (const QImage image = reader.read(); !image.isNull())
        QGuiApplication::clipboard()->setImage(image);
}

void Desktop::copyImage(const QVariant &image)
{
    if (const QImage picture = image.value<QImage>(); !picture.isNull())
        QGuiApplication::clipboard()->setImage(picture);
}

QStringList Desktop::clipboardFiles()
{
    const QMimeData *data = QGuiApplication::clipboard()->mimeData();
    if (!data)
        return {};
    if (data->hasUrls()) {
        if (const QStringList files = localFiles(data->urls()); !files.isEmpty())
            return files;
    }
    // Text from an office program also comes as a picture
    if (!data->hasImage() || data->hasText())
        return {};
    const QImage image = QGuiApplication::clipboard()->image();
    const QString path = Outbox::newFile(u"Image"_s, u"png"_s);
    return !image.isNull() && image.save(path) ? QStringList{path} : QStringList{};
}

QStringList Desktop::localFiles(const QList<QUrl> &urls)
{
    QStringList files;
    for (const QUrl &url : urls) {
        if (url.isLocalFile() && QFileInfo(url.toLocalFile()).isFile())
            files.append(url.toLocalFile());
    }
    return files;
}

QVariantMap Desktop::describe(const QString &path)
{
    const QFileInfo file(path);
    const QString mime = QMimeDatabase().mimeTypeForFile(file).name();
    return {{u"path"_s, path},
            {u"name"_s, file.fileName()},
            {u"ending"_s, file.suffix().toUpper()},
            {u"size"_s, formatSize(file.size())},
            {u"picture"_s, mime.startsWith("image/"_L1) && mime != "image/svg+xml"_L1},
            {u"video"_s, mime.startsWith("video/"_L1)}};
}

void Desktop::sendFiles(const QVariantMap &request)
{
    if (request.value(u"documents"_s).toBool())
        return Core::instance()->send(request);
    ++m_preparing;
    Q_EMIT preparingChanged();
    QThreadPool::globalInstance()->start([request] {
        const bool hd = request.value(u"hd"_s).toBool();
        QVariantList files;
        QStringList errors;
        for (const QVariant &entry : request.value(u"files"_s).toList()) {
            QVariantMap file = entry.toMap();
            const QString path = file.value(u"path"_s).toString();
            const QVariantMap known = describe(path);
            if (known.value(u"video"_s).toBool() || Outbox::needsVideo(path)) {
                QString error;
                const QString made = Outbox::video(path, file, hd, &error);
                if (made.isEmpty()) {
                    errors.append(u"%1: %2"_s.arg(known.value(u"name"_s).toString(), error));
                    continue;
                }
                file.insert(u"path"_s, made);
                file.insert(u"gif"_s, file.value(u"gif"_s).toBool() || known.value(u"picture"_s).toBool());
            } else if (known.value(u"picture"_s).toBool()) {
                file.insert(u"path"_s, Outbox::picture(path, hd));
            }
            files.append(file);
        }
        QVariantMap ready = request;
        ready.insert(u"files"_s, files);
        QMetaObject::invokeMethod(
            qApp,
            [ready, errors] {
                if (theDesktop) {
                    --theDesktop->m_preparing;
                    Q_EMIT theDesktop->preparingChanged();
                    if (!errors.isEmpty())
                        Q_EMIT theDesktop->notPrepared(errors.join(u'\n'), ready.value(u"pane"_s).toInt());
                }
                if (Core *core = Core::instance(); core && !ready.value(u"files"_s).toList().isEmpty())
                    core->send(ready);
            },
            Qt::QueuedConnection);
    });
}

QString Desktop::newFile(const QString &kind, const QString &ending)
{
    return Outbox::newFile(kind, ending);
}

void Desktop::openUrl(const QString &url)
{
    const Savings::Usual usual;
    if (m_outside)
        QDesktopServices::openUrl(QUrl(url));
}

void Desktop::showFile(const QString &path)
{
    if (!m_outside)
        return;
    QDBusMessage call = QDBusMessage::createMethodCall(u"org.freedesktop.FileManager1"_s, u"/org/freedesktop/FileManager1"_s,
                                                       u"org.freedesktop.FileManager1"_s, u"ShowItems"_s);
    call << QStringList{QUrl::fromLocalFile(path).toString(QUrl::FullyEncoded)} << QString();
    auto *watcher = new QDBusPendingCallWatcher(QDBusConnection::sessionBus().asyncCall(call), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [path, watcher] {
        // Not every file manager can point at a file
        const Savings::Usual usual;
        if (watcher->isError())
            QDesktopServices::openUrl(QUrl::fromLocalFile(QFileInfo(path).absolutePath()));
        watcher->deleteLater();
    });
}

void Desktop::raise()
{
    bring(m_window);
}

void Desktop::bring(QWindow *window)
{
    if (!window)
        return;
    const bool covered = window->isVisible() && !window->isActive();
    if (window->visibility() == QWindow::Minimized)
        window->showNormal();
    else
        window->show();
    window->raise();
    if (KWindowSystem::isPlatformX11()) {
        KWindowSystem::updateStartupId(window);
        KWindowSystem::activateWindow(window);
        return;
    }
    // The AppImage has KWindowSystem only for X11, on Wayland it would do nothing there
    const bool allowed = !qEnvironmentVariableIsEmpty("XDG_ACTIVATION_TOKEN");
    if (allowed || !covered)
        window->requestActivate();
    if (!covered)
        return;
    // On Wayland a window may only come to the front with a permission, and a key of KDE does not always bring one along.
    // One that has just opened needs none, so it closes and opens again where it was.
    const auto again = [window] {
        if (!window->isVisible() || window->isActive())
            return;
        window->hide();
        window->show();
        window->requestActivate();
    };
    if (allowed)
        QTimer::singleShot(250, window, again);
    else
        again();
}

void Desktop::allow(const QString &token)
{
    if (token.isEmpty())
        return;
    // Qt takes it from there with the next window that wants to the front. An old one would only be refused
    qputenv("XDG_ACTIVATION_TOKEN", token.toUtf8());
    QTimer::singleShot(3000, qApp, [token] {
        if (qEnvironmentVariable("XDG_ACTIVATION_TOKEN") == token)
            qunsetenv("XDG_ACTIVATION_TOKEN");
    });
}

void Desktop::allowTray()
{
    if (const QString token = m_tray ? m_tray->providedToken() : QString(); token != m_trayToken) {
        m_trayToken = token;
        allow(token);
    }
}

void Desktop::tidy()
{
    // What was taken down is deleted a moment later
    QTimer::singleShot(500, this, [this] {
        auto *window = qobject_cast<QQuickWindow *>(m_window.data());
        if (!window || window->isVisible())
            return;
        // The connection to the graphics card is only given up by a window that is not to keep it
        window->setPersistentGraphics(false);
        window->setPersistentSceneGraph(false);
        window->releaseResources();
        window->setPersistentGraphics(true);
        window->setPersistentSceneGraph(true);
        QPixmapCache::clear();
        if (QQmlEngine *engine = qmlEngine(window)) {
            engine->trimComponentCache();
            engine->collectGarbage();
        }
#ifdef __GLIBC__
        malloc_trim(0);
#endif
    });
}

void Desktop::restart()
{
    if (!m_outside)
        return;
    m_restarting = true;
    m_restartsHidden = m_window && !m_window->isVisible();
    QCoreApplication::quit();
}

QString Desktop::formatSize(qint64 bytes)
{
    return QLocale().formattedDataSize(bytes, bytes < 1'000'000 ? 0 : 1, QLocale::DataSizeSIFormat);
}

QString Desktop::country(const QString &code)
{
    // Qt knows the names only in English. ICU, which Qt works with, has them in every language
    QVarLengthArray<char16_t, 80> name(80);
    UErrorCode error = U_ZERO_ERROR;
    const QByteArray place = "und_" + code.toLatin1(), language = QLocale().name().toLatin1();
    const int length = uloc_getDisplayCountry(place.constData(), language.constData(), name.data(), int(name.size()), &error);
    return U_FAILURE(error) || length <= 0 || length > name.size() ? code : QString::fromUtf16(name.constData(), length);
}
