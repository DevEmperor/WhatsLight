#include "windowplace.h"

#include <QDir>
#include <QEvent>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QJsonDocument>
#include <QJsonObject>
#include <QPlatformSurfaceEvent>
#include <QSaveFile>
#include <QScreen>
#include <QStandardPaths>
#include <fcntl.h>
#include <qpa/qplatformwindow_p.h>
#include <sys/file.h>
#include <unistd.h>

using namespace Qt::StringLiterals;

namespace {
// Held as long as this program has the window. The system opens it when the program ends in any way
int lock = -1;

QString fileName()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericStateLocation) + u"/whatslight/window.json"_s;
}

QJsonObject saved()
{
    QFile file(fileName());
    return file.open(QIODevice::ReadOnly) ? QJsonDocument::fromJson(file.readAll()).object() : QJsonObject();
}

// Where a window lies can only be known and set outside of Wayland
bool placeable()
{
    return !QGuiApplication::platformName().startsWith("wayland"_L1);
}
} // namespace

QList<QByteArray> WindowPlace::arguments()
{
    // Elsewhere the desktop itself starts a program with an id
    if (!qEnvironmentVariableIsSet("WAYLAND_DISPLAY"))
        return {};
    // A second start only talks to the first one. With the same id it would take the place away from its window
    QDir().mkpath(QFileInfo(fileName()).path());
    lock = open(QFile::encodeName(fileName() + u".lock"_s).constData(), O_CREAT | O_RDWR | O_CLOEXEC, 0600);
    if (lock >= 0 && flock(lock, LOCK_EX | LOCK_NB) != 0) {
        letGo();
        return {};
    }
    const QByteArray session = saved()[u"session"].toString().toLatin1();
    if (session.isEmpty() || session.contains('_'))
        return {};
    // Qt wants a key behind the id
    return {"-session", session + "_whatslight"};
}

void WindowPlace::letGo()
{
    if (lock >= 0)
        close(lock);
    lock = -1;
}

WindowPlace::WindowPlace(QWindow *window, QObject *parent)
    : QObject(parent)
    , m_window(window)
{
    restore();
    window->installEventFilter(this);
    m_timer.setSingleShot(true);
    m_timer.setInterval(700);
    connect(&m_timer, &QTimer::timeout, this, &WindowPlace::save);
    for (const auto change : {&QWindow::widthChanged, &QWindow::heightChanged, &QWindow::xChanged, &QWindow::yChanged})
        connect(window, change, this, &WindowPlace::note);
    connect(window, &QWindow::windowStateChanged, this, [this](Qt::WindowState state) {
        // Only of a window that stood there maximized. Before that the state comes and goes once
        if (m_normal.isValid() && state == Qt::WindowNoState && m_window->isExposed())
            QTimer::singleShot(0, m_window, [this, size = std::exchange(m_normal, QSize())] { m_window->resize(size); });
        note();
    });
}

WindowPlace::~WindowPlace()
{
    if (m_timer.isActive() || m_named)
        save();
}

void WindowPlace::restore()
{
    const QJsonObject place = saved();
    const QScreen *screen = m_window->screen();
    const QSize size(place[u"width"].toInt(), place[u"height"].toInt());
    if (screen && size.width() >= m_window->minimumWidth() && size.height() >= m_window->minimumHeight()) {
        // The screen may be a smaller one by now
        m_window->resize(size.boundedTo(screen->availableVirtualGeometry().size()));
        const QPoint corner(place[u"x"].toInt(), place[u"y"].toInt());
        const QRect wanted(corner, m_window->size());
        if (placeable() && place.contains(u"x"_s) && screen->availableVirtualGeometry().intersects(wanted.adjusted(80, 0, -80, -80)))
            m_window->setPosition(corner);
    }
    m_place = QRect(m_window->position(), m_window->size());
    m_maximized = place[u"maximized"].toBool();
    if (m_maximized) {
        m_normal = m_place.size();
        m_window->setWindowStates(Qt::WindowMaximized);
    }
}

void WindowPlace::nameWindow()
{
    // The way to Qt's window is private and may look different in another version, until this is built again
    if (m_named || placeable() || qstrcmp(qVersion(), QT_VERSION_STR) != 0)
        return;
#if QT_CONFIG(wayland) && QT_VERSION >= QT_VERSION_CHECK(6, 10, 0)
    if (auto *window = m_window->nativeInterface<QNativeInterface::Private::QWaylandWindow>()) {
        window->setSessionRestoreId(u"main"_s);
        m_named = true;
        m_timer.start();
    }
#endif
}

bool WindowPlace::eventFilter(QObject *object, QEvent *event)
{
    // The window of the platform goes when the window hides and is another one afterwards
    if (object == m_window && event->type() == QEvent::PlatformSurface) {
        const auto type = static_cast<QPlatformSurfaceEvent *>(event)->surfaceEventType();
        if (type == QPlatformSurfaceEvent::SurfaceCreated)
            nameWindow();
        else
            m_named = false;
    }
    return QObject::eventFilter(object, event);
}

void WindowPlace::note()
{
    // Size and state change one after the other, so neither is looked at before it is quiet
    m_timer.start();
}

void WindowPlace::save()
{
    m_timer.stop();
    // Neither of a hidden or minimized window nor of a full screen
    if (m_window && m_window->isVisible() && !(m_window->windowStates() & (Qt::WindowMinimized | Qt::WindowFullScreen))) {
        m_maximized = m_window->windowStates() & Qt::WindowMaximized;
        if (!m_maximized)
            m_place = QRect(m_window->position(), m_window->size());
    }
    QJsonObject place{{u"width"_s, m_place.width()}, {u"height"_s, m_place.height()}, {u"maximized"_s, m_maximized}};
    if (placeable()) {
        place[u"x"_s] = m_place.x();
        place[u"y"_s] = m_place.y();
    } else if (const QString session = qGuiApp->sessionId(); !session.isEmpty()) {
        place[u"session"_s] = session;
    }
    QDir().mkpath(QFileInfo(fileName()).path());
    QSaveFile file(fileName());
    if (file.open(QIODevice::WriteOnly)) {
        file.write(QJsonDocument(place).toJson(QJsonDocument::Compact));
        file.commit();
    }
}

#include "moc_windowplace.cpp"
