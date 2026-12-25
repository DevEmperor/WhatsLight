#include "desktop.h"

#include "core.h"
#include "messagetext.h"

#include <KNotification>
#include <KNotificationReplyAction>
#include <KStatusNotifierItem>
#include <KWindowSystem>
#include <QAction>
#include <QClipboard>
#include <QCoreApplication>
#include <QDateTime>
#include <QDesktopServices>
#include <QDir>
#include <QFileInfo>
#include <QGuiApplication>
#include <QIcon>
#include <QImageReader>
#include <QImageWriter>
#include <QJSEngine>
#include <QLocale>
#include <QMenu>
#include <QMimeData>
#include <QMimeDatabase>
#include <QPainter>
#include <QSoundEffect>
#include <QStandardPaths>
#include <QThreadPool>
#include <QUuid>
#include <QWindow>

using namespace Qt::StringLiterals;

namespace {
Desktop *theDesktop = nullptr;
// The size WhatsApp sends pictures in
constexpr int longestEdge = 1600;

QString autostartFile()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation)
        + u"/autostart/net.devemperor.whatslight.desktop"_s;
}

// Files made for sending. They are removed with the next start.
QString outbox()
{
    const QString folder = QStandardPaths::writableLocation(QStandardPaths::CacheLocation) + u"/outbox"_s;
    QDir().mkpath(folder);
    return folder;
}

QString newFile(const QString &ending)
{
    const QString time = QDateTime::currentDateTime().toString(u"yyyy-MM-dd 'at' HH.mm.ss"_s);
    const QString id = QUuid::createUuid().toString(QUuid::Id128).left(4);
    return outbox() + u"/Image %1 %2.%3"_s.arg(time, id, ending);
}

// Returns the original if it cannot be read, WhatsApp then gets it as it is
QString prepared(const QString &path)
{
    QImageReader reader(path);
    reader.setAutoTransform(true);
    reader.setDecideFormatFromContent(true);
    const QByteArray format = reader.format();
    if (!reader.canRead() || format == "gif" || format == "svg" || reader.supportsAnimation())
        return path;
    const QSize size = reader.size();
    if (size.isValid() && qMax(size.width(), size.height()) > longestEdge)
        reader.setScaledSize(size.scaled(longestEdge, longestEdge, Qt::KeepAspectRatio));
    QImage image = reader.read();
    if (image.isNull())
        return path;
    if (image.hasAlphaChannel()) {
        QImage opaque(image.size(), QImage::Format_RGB32);
        opaque.fill(Qt::white);
        QPainter(&opaque).drawImage(0, 0, image);
        image = opaque;
    }
    // A new picture has none of the notes of the old one
    QImage clean = image.convertToFormat(QImage::Format_RGB32);
    for (const QString &key : clean.textKeys())
        clean.setText(key, {});
    const QString target = newFile(u"jpg"_s);
    QImageWriter writer(target, "jpeg");
    writer.setQuality(88);
    writer.setOptimizedWrite(true);
    return writer.write(clean) ? target : path;
}
} // namespace

Desktop::Desktop(QObject *parent)
    : QObject(parent)
{
    theDesktop = this;
    QDir(outbox()).removeRecursively();
}

Desktop::~Desktop()
{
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

QString Desktop::version() const
{
    return QCoreApplication::applicationVersion();
}

bool Desktop::autostart() const
{
    return QFileInfo::exists(autostartFile());
}

void Desktop::setAutostart(bool on)
{
    if (!m_outside || on == autostart())
        return;
    if (on) {
        QDir().mkpath(QFileInfo(autostartFile()).path());
        QFile file(autostartFile());
        if (file.open(QIODevice::WriteOnly)) {
            file.write("[Desktop Entry]\nType=Application\nName=WhatsLight\nIcon=net.devemperor.whatslight\n"
                       "Exec=whatslight --hidden\nX-GNOME-Autostart-enabled=true\n");
        }
    } else {
        QFile::remove(autostartFile());
    }
    Q_EMIT autostartChanged();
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
        auto *menu = new QMenu;
        connect(menu->addAction(tr("Open WhatsLight")), &QAction::triggered, this, &Desktop::raise);
        menu->addSeparator();
        connect(menu->addAction(tr("Quit")), &QAction::triggered, this, &Desktop::quitRequested);
        m_tray->setContextMenu(menu);
        connect(m_tray, &KStatusNotifierItem::activateRequested, this, &Desktop::toggleRequested);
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
    if (!m_outside)
        return;
    qGuiApp->setBadgeNumber(messages);
    refreshTray();
    if (m_tray) {
        m_tray->setToolTip(u"net.devemperor.whatslight"_s, u"WhatsLight"_s,
                           messages == 0       ? tr("No unread messages")
                               : messages == 1 ? tr("1 unread message")
                               : chats == 1    ? tr("%1 unread messages in 1 chat").arg(messages)
                                               : tr("%1 unread messages in %2 chats").arg(messages).arg(chats));
    }
}

void Desktop::refreshTray()
{
    if (!m_tray)
        return;
    QIcon icon;
    for (const int size : {22, 32, 44, 64}) {
        QPixmap picture = QIcon(u":/qt/qml/WhatsLight/icons/app/tray.svg"_s).pixmap(QSize(size, size), 1.0);
        if (m_unread > 0) {
            QPainter painter(&picture);
            painter.setRenderHint(QPainter::Antialiasing);
            const double dot = size * 0.42;
            const QRectF circle(size - dot, 0, dot, dot);
            painter.setCompositionMode(QPainter::CompositionMode_Clear);
            painter.drawEllipse(circle.adjusted(-size * 0.05, -size * 0.05, size * 0.05, size * 0.05));
            painter.setCompositionMode(QPainter::CompositionMode_SourceOver);
            painter.setPen(Qt::NoPen);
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
    const QString chat = data.value(u"chat"_s).toString();
    const QString message = data.value(u"message"_s).toString();
    // The newest message of a chat replaces the one before
    KNotification *notification = m_notifications.value(chat);
    const bool known = notification;
    if (!known) {
        notification = new KNotification(u"message"_s, KNotification::CloseOnTimeout, this);
        notification->setComponentName(u"whatslight"_s);
        m_notifications.insert(chat, notification);
    }
    notification->setTitle(data.value(u"title"_s).toString());
    notification->setText(data.value(u"body"_s).toString().toHtmlEscaped());
    notification->setIconName(u"net.devemperor.whatslight"_s);
    if (const QString picture = data.value(u"picture"_s).toString(); !picture.isEmpty()) {
        QImageReader reader(picture);
        reader.setDecideFormatFromContent(true);
        reader.setScaledSize({96, 96});
        notification->setPixmap(QPixmap::fromImage(reader.read()));
    }
    notification->clearActions();
    connect(notification->addDefaultAction(tr("Open")), &KNotificationAction::activated, this,
            [this, chat, message] { Q_EMIT openChat(chat, message); });
    connect(notification->addAction(tr("Mark as read")), &KNotificationAction::activated, this,
            [this, chat] { Q_EMIT markRead(chat); });
    if (data.value(u"reply"_s).toBool()) {
        auto answer = std::make_unique<KNotificationReplyAction>(tr("Reply"));
        answer->setPlaceholderText(tr("Type a message"));
        connect(answer.get(), &KNotificationReplyAction::replied, this,
                [this, chat](const QString &text) { Q_EMIT reply(chat, text); });
        notification->setReplyAction(std::move(answer));
    }
    notification->sendEvent();
    if (data.value(u"sound"_s).toBool())
        play(u"message"_s);
}

void Desktop::closeNotification(const QString &chat)
{
    if (const QPointer<KNotification> notification = m_notifications.take(chat))
        notification->close();
}

void Desktop::announceCall(const QVariantMap &data)
{
    if (!m_outside || !data.value(u"notify"_s).toBool())
        return;
    closeCall();
    m_call = new KNotification(u"call"_s, KNotification::Persistent, this);
    m_call->setComponentName(u"whatslight"_s);
    m_call->setTitle(data.value(u"title"_s).toString());
    m_call->setText(data.value(u"body"_s).toString().toHtmlEscaped());
    m_call->setIconName(u"net.devemperor.whatslight"_s);
    m_call->setUrgency(KNotification::CriticalUrgency);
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

void Desktop::play(const QString &sound)
{
    if (!m_outside)
        return;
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
    const QString path = newFile(u"png"_s);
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
    QThreadPool::globalInstance()->start([request] {
        QStringList paths;
        for (const QString &path : request.value(u"paths"_s).toStringList())
            paths.append(describe(path).value(u"picture"_s).toBool() ? prepared(path) : path);
        QVariantMap ready = request;
        ready.insert(u"paths"_s, paths);
        QMetaObject::invokeMethod(
            qApp,
            [ready] {
                if (Core *core = Core::instance())
                    core->send(ready);
            },
            Qt::QueuedConnection);
    });
}

void Desktop::openUrl(const QString &url)
{
    if (m_outside)
        QDesktopServices::openUrl(QUrl(url));
}

void Desktop::raise()
{
    if (!m_window)
        return;
    if (m_window->visibility() == QWindow::Minimized)
        m_window->showNormal();
    else
        m_window->show();
    m_window->raise();
    KWindowSystem::updateStartupId(m_window);
    KWindowSystem::activateWindow(m_window);
}

QString Desktop::formatSize(qint64 bytes)
{
    return QLocale(QLocale::English).formattedDataSize(bytes, bytes < 1'000'000 ? 0 : 1, QLocale::DataSizeSIFormat);
}
