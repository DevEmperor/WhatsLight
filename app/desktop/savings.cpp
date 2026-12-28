#include "savings.h"

#include <QDir>
#include <QFile>
#include <QGuiApplication>
#include <QOpenGLContext>
#include <QOpenGLFunctions>
#include <QQuickWindow>
#include <QSaveFile>
#include <QStandardPaths>
#include <QTimer>
#include <atomic>

#ifdef __GLIBC__
#include <malloc.h>
#endif
#include <sys/prctl.h>

using namespace Qt::StringLiterals;

namespace {
constexpr auto chosen = "__EGL_VENDOR_LIBRARY_FILENAMES";
// Nobody but this program has a say, and it has not seen yet which card it is
std::atomic_bool undecided = false;

// Whether something else already decides about the card
bool decided()
{
    for (const char *name : {chosen, "__EGL_VENDOR_LIBRARY_DIRS", "__NV_PRIME_RENDER_OFFLOAD", "__GLX_VENDOR_LIBRARY_NAME", "DRI_PRIME"}) {
        if (qEnvironmentVariableIsSet(name))
            return true;
    }
    return false;
}

QString noteFile()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericCacheLocation) + u"/whatslight/graphics"_s;
}

// The driver all cards but those of NVIDIA have, if one of NVIDIA is there as well
QString mesa()
{
    for (const QString &folder : {u"/etc/glvnd/egl_vendor.d"_s, u"/usr/share/glvnd/egl_vendor.d"_s}) {
        const QStringList drivers = QDir(folder).entryList({u"*.json"_s}, QDir::Files);
        const QStringList ours = drivers.filter(u"mesa"_s);
        if (ours.size() == 1 && drivers.size() > 1)
            return folder + u'/' + ours.first();
    }
    return {};
}

// Which cards there are, and which one shows the picture when the computer starts
QByteArray cards()
{
    QByteArray found;
    const QDir folder(u"/sys/class/drm"_s);
    const QStringList names = folder.entryList({u"card?"_s, u"card??"_s}, QDir::AllEntries | QDir::System, QDir::Name);
    for (const QString &name : names) {
        for (const auto &part : {u"vendor"_s, u"device"_s, u"boot_vga"_s, u"boot_display"_s}) {
            QFile file(folder.filePath(name + u"/device/"_s + part));
            if (file.open(QIODevice::ReadOnly))
                found += file.readAll().trimmed() + ' ';
        }
        found += '\n';
    }
    return found;
}

void trim()
{
#ifdef __GLIBC__
    malloc_trim(0);
#endif
}
}

void Savings::begin()
{
#ifdef __GLIBC__
    // Otherwise up to eight areas per core, each with holes of its own
    mallopt(M_ARENA_MAX, 2);
    // Naming them also keeps the C library from raising them after the first large picture
    mallopt(M_MMAP_THRESHOLD, 128 * 1024);
    mallopt(M_TRIM_THRESHOLD, 128 * 1024);
#endif
    prctl(PR_SET_THP_DISABLE, 1, 0, 0, 0);
}

void Savings::oneDriver()
{
    undecided = !decided();
    QFile note(noteFile());
    if (!undecided || !note.open(QIODevice::ReadOnly) || note.readAll() != cards())
        return;
    const QString driver = mesa();
    if (driver.isEmpty())
        return;
    qputenv(chosen, driver.toLocal8Bit());
    // Videos otherwise ask the other card as well
    if (!qEnvironmentVariableIsSet("QT_FFMPEG_DECODING_HW_DEVICE_TYPES"))
        qputenv("QT_FFMPEG_DECODING_HW_DEVICE_TYPES", "vaapi");
}

void Savings::watch(QQuickWindow *window)
{
    QObject::connect(window, &QQuickWindow::sceneGraphInitialized, window, [window] {
        // In the thread that draws
        QOpenGLContext *context = QOpenGLContext::currentContext();
        if (!undecided || !context || mesa().isEmpty())
            return;
        undecided = false;
        // The drivers are loaded. Programs that are started from here choose for themselves
        QMetaObject::invokeMethod(window, [] { qunsetenv(chosen); }, Qt::QueuedConnection);
        const auto says = [context](GLenum name) { return QByteArray(reinterpret_cast<const char *>(context->functions()->glGetString(name))); };
        const QByteArray renderer = says(GL_RENDERER);
        // Without a card for the one driver the processor would draw
        if (!says(GL_VERSION).contains("Mesa") || renderer.contains("llvmpipe") || renderer.contains("softpipe")) {
            QFile::remove(noteFile());
            return;
        }
        QDir().mkpath(noteFile().section(u'/', 0, -2));
        QSaveFile note(noteFile());
        if (note.open(QIODevice::WriteOnly)) {
            note.write(cards());
            note.commit();
        }
    }, Qt::DirectConnection);

    // The first messages after a start leave much behind, and so does somebody who has looked at pictures and videos
    auto *timer = new QTimer(window);
    timer->setSingleShot(true);
    timer->setInterval(30'000);
    QObject::connect(timer, &QTimer::timeout, window, [timer] {
        trim();
        if (qGuiApp->applicationState() != Qt::ApplicationActive)
            timer->start(300'000);
    });
    QObject::connect(qGuiApp, &QGuiApplication::applicationStateChanged, timer, [timer](Qt::ApplicationState state) {
        if (state == Qt::ApplicationActive)
            timer->stop();
        else
            timer->start(15'000);
    });
    timer->start();
}

Savings::Usual::Usual()
{
    prctl(PR_SET_THP_DISABLE, 0, 0, 0, 0);
}

Savings::Usual::~Usual()
{
    prctl(PR_SET_THP_DISABLE, 1, 0, 0, 0);
}
