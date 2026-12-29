#include "chatwindows.h"
#include "core.h"
#include "demo/demoimages.h"
#include "desktop.h"
#include "installation.h"
#ifdef WHATSLIGHT_DEVELOPMENT
#include "demo/hand.h"
#endif
#include "pictureprovider.h"
#include "savings.h"
#include "spelling.h"
#include "updater.h"
#include "windowplace.h"
#include "words.h"

#include <KDBusService>
#include <QApplication>
#include <QCommandLineParser>
#include <QDBusConnection>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QFont>
#include <QIcon>
#include <QJsonDocument>
#include <QProcess>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QTimer>
#include <csignal>
#include <cstdio>

using namespace Qt::StringLiterals;

namespace {
QString settingsFile()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + u"/whatslight/settings.json"_s;
}

// Qt reads the zoom before the application object exists. True if there is one.
bool applyZoom()
{
    if (qEnvironmentVariableIsSet("QT_SCALE_FACTOR"))
        return false;
    QFile file(settingsFile());
    if (!file.open(QIODevice::ReadOnly))
        return false;
    const double zoom = QJsonDocument::fromJson(file.readAll())[u"zoom"].toDouble(1);
    if (zoom < 0.5 || zoom > 3 || zoom == 1)
        return false;
    qputenv("QT_SCALE_FACTOR", QByteArray::number(zoom));
    return true;
}

// A link to a chat, group or call among the arguments
QString linkIn(const QStringList &arguments)
{
    for (const QString &argument : arguments) {
        if (argument.startsWith("whatsapp:"_L1) || argument.startsWith("https://wa.me/"_L1)
            || argument.startsWith("https://chat.whatsapp.com/"_L1) || argument.startsWith("https://call.whatsapp.com/"_L1))
            return argument;
    }
    return {};
}

// A variable that only this program has to see like this while it starts, not what it starts itself later
class Lent
{
public:
    Lent(const char *name, const char *value)
        : m_name(name)
        , m_there(qEnvironmentVariableIsSet(name))
        , m_before(qgetenv(name))
    {
        value ? (void)qputenv(name, value) : (void)qunsetenv(name);
    }
    ~Lent() { m_there ? (void)qputenv(m_name, m_before) : (void)qunsetenv(m_name); }
    Q_DISABLE_COPY_MOVE(Lent)

private:
    const char *m_name;
    bool m_there;
    QByteArray m_before;
};
} // namespace

int main(int argc, char *argv[])
{
    Savings::begin();
    // Before anything looks at the environment
    Installation::begin();
    // An older WhatsLight asks a new one this before it leaves its place to it. That needs no window
    if (argc == 2 && qstrcmp(argv[1], "--version") == 0) {
        std::puts("whatslight " WHATSLIGHT_VERSION);
        return 0;
    }
    // Without this, writing to a program that just ended ends this one too. Rust only takes care of it in programs of its own
    std::signal(SIGPIPE, SIG_IGN);
    const bool zoomed = applyZoom();
    QQuickStyle::setStyle(u"Basic"_s);
    QList<char *> given(argv, argv + argc);
    const auto has = [&](const char *option) { return std::ranges::any_of(given, [&](const char *one) { return qstrcmp(one, option) == 0; }); };
    QCoreApplication::setApplicationVersion(QStringLiteral(WHATSLIGHT_VERSION));
    if (Installation::portable() && (!has("--demo") || qEnvironmentVariableIsSet("WHATSLIGHT_TEST_RELEASES"))) {
        const QCoreApplication small(argc, argv);
        Installation::handOver(QCoreApplication::arguments().mid(1));
    }
    // Made-up chats leave the window of the real ones alone. Qt takes out the arguments it knows before the rest is read
    QList<QByteArray> remembered = has("--demo") && !has("--outside") ? QList<QByteArray>() : WindowPlace::arguments();
    for (qsizetype i = 0; i < remembered.size(); ++i)
        given.insert(i + 1, remembered[i].data());
    argc = int(given.size());
    given.append(nullptr);
    // The AppImage brings its own Qt, which can't load the parts of the one of the system. It asks the desktop to show
    // the dialogs for files instead.
    std::vector<std::unique_ptr<Lent>> lent;
    if (Installation::portable()) {
        lent.push_back(std::make_unique<Lent>("QT_QPA_PLATFORMTHEME", "xdgdesktopportal"));
        for (const char *name : {"QT_PLUGIN_PATH", "QML_IMPORT_PATH", "QML2_IMPORT_PATH", "QT_STYLE_OVERRIDE"})
            lent.push_back(std::make_unique<Lent>(name, nullptr));
    }
    Savings::oneDriver();
    QApplication app(argc, given.data());
    QApplication::setApplicationName(u"whatslight"_s);
    QApplication::setOrganizationDomain(u"devemperor.net"_s);
    QApplication::setApplicationDisplayName(u"WhatsLight"_s);
    QApplication::setDesktopFileName(u"net.devemperor.whatslight"_s);
    QApplication::setWindowIcon(QIcon(u":/qt/qml/WhatsLight/icons/app/whatslight.svg"_s));
    QApplication::setQuitOnLastWindowClosed(false);

    QCommandLineParser parser;
    parser.setApplicationDescription(u"WhatsApp client for Linux"_s);
    parser.addHelpOption();
    parser.addVersionOption();
    parser.addPositionalArgument(u"link"_s, u"whatsapp:// link to open, or files after --send"_s, u"[link or files]"_s);
    const QCommandLineOption hidden(u"hidden"_s, u"Start in the tray"_s);
    // These also reach the WhatsLight that runs already
    const QCommandLineOption page(u"open"_s, u"Show chats, calls, status, channels, settings or new-chat"_s, u"page"_s);
    const QCommandLineOption send(u"send"_s, u"Send files, the window asks to whom"_s);
    const QCommandLineOption lock(u"lock"_s, u"Lock WhatsLight, if it has a code"_s);
    const QCommandLineOption toggle(u"toggle"_s, u"Show the window, or hide it if it is in front"_s);
    const QCommandLineOption call(u"call"_s, u"In a call: accept, end or mute"_s, u"what"_s);
    const QCommandLineOption quit(u"quit"_s, u"Quit WhatsLight, also in the tray"_s);
    const QCommandLineOption demo(u"demo"_s, u"Show made-up chats, without any account"_s);
    // For development and pictures of the app
    QCommandLineOption unlinked(u"unlinked"_s, u"Demo: before an account is linked"_s);
    QCommandLineOption theme(u"theme"_s, u"Demo: light or dark"_s, u"name"_s);
    QCommandLineOption language(u"language"_s, u"Demo: language of the window"_s, u"code"_s, u"en"_s);
    QCommandLineOption size(u"size"_s, u"Demo: size of the window"_s, u"width x height"_s);
    QCommandLineOption script(u"script"_s, u"Demo: file with JavaScript that runs inside the window"_s, u"file"_s);
    QCommandLineOption grab(u"grab"_s, u"Demo: save a picture of the window and quit"_s, u"file"_s);
    QCommandLineOption wait(u"wait"_s, u"Demo: milliseconds before the picture"_s, u"time"_s, u"1500"_s);
    QCommandLineOption outside(u"outside"_s, u"Demo: with tray, notifications and sounds"_s);
    for (QCommandLineOption *option : {&unlinked, &theme, &language, &size, &script, &grab, &wait, &outside})
        option->setFlags(QCommandLineOption::HiddenFromHelp);
    parser.addOptions({hidden, page, send, lock, toggle, call, quit, demo, unlinked, theme, language, size, script, grab, wait, outside});
    parser.process(app);
    const bool madeUp = parser.isSet(demo);

    std::unique_ptr<KDBusService> service;
    // For tools/real.sh: the real chats, but nothing leaves this window, see core/src/guard.rs
    const bool onlyLooks = !madeUp && !qEnvironmentVariableIsEmpty("WHATSLIGHT_ONLY_LOOK");
    if (onlyLooks)
        // If it may have that name, the key for the window cannot start another one meanwhile
        QDBusConnection::sessionBus().registerService(u"net.devemperor.whatslight"_s);
    else if (!madeUp || parser.isSet(outside))
        // Does not return if there is a WhatsLight already
        service = std::make_unique<KDBusService>(KDBusService::Unique);
    if (parser.isSet(lock) || parser.isSet(call) || parser.isSet(quit))
        return 0;

    // The order of WhatsApp Web, the first font that is installed counts. The last one has the emoji that are newer
    // than Qt.
    QFont font;
    font.setFamilies({u"Segoe UI"_s, u"Helvetica"_s, u"Arial"_s, u"sans-serif"_s, u"Noto Color Emoji"_s});
    QApplication::setFont(font);

    Words::choose(madeUp ? parser.value(language) : Words::chosen(settingsFile()));
    Core core(nullptr);
    Desktop desktop(nullptr);
    QVariantMap options;
    std::unique_ptr<QTemporaryDir> folder;
    if (madeUp) {
        folder = std::make_unique<QTemporaryDir>();
        writeDemoPictures(folder->path());
        options = {{u"demo"_s, true}, {u"unlinked"_s, parser.isSet(unlinked)}, {u"folder"_s, folder->path()}};
        desktop.setOutside(parser.isSet(outside));
        Updater::allowTests();
    } else if (onlyLooks) {
        desktop.setOutside(false);
    }
    // Before the window, which shows what it finds
    Spelling spelling((madeUp ? folder->path() : QStandardPaths::writableLocation(QStandardPaths::GenericDataLocation) + u"/whatslight"_s) + u"/hunspell"_s, madeUp);
    if (service) {
        Installation::outlast();
        Installation::announceStart(false);
    }

    QQmlApplicationEngine engine;
    lent.clear();
    auto *pictures = new PictureProvider;
    engine.addImageProvider(u"picture"_s, pictures);
    QObject::connect(&app, &QCoreApplication::aboutToQuit, [pictures] { pictures->stop(); });
    engine.setInitialProperties({{u"themeName"_s, parser.value(theme)}});
    engine.loadFromModule("WhatsLight", "Main");
    auto *window = engine.rootObjects().isEmpty() ? nullptr : qobject_cast<QQuickWindow *>(engine.rootObjects().first());
    if (!window)
        return 1;
    desktop.setWindow(window);
    Savings::watch(window);
    auto chatWindows = std::make_unique<ChatWindows>(&core, &desktop, service != nullptr, parser.value(theme));
    std::unique_ptr<WindowPlace> place;
    if (const QStringList parts = parser.value(size).split(u'x'); parts.size() == 2)
        window->resize(parts[0].toInt(), parts[1].toInt());
    else if (service)
        place = std::make_unique<WindowPlace>(window);
    core.start(options);

    const auto open = [&](const QStringList &arguments, const QString &folder) {
        if (parser.isSet(send)) {
            QStringList files;
            for (const QString &name : arguments) {
                if (const QFileInfo file(QDir(folder).absoluteFilePath(name)); file.isFile())
                    files.append(file.absoluteFilePath());
            }
            if (!files.isEmpty())
                Q_EMIT desktop.sendRequested(files);
        } else if (parser.isSet(page)) {
            Q_EMIT desktop.pageRequested(parser.value(page));
        } else if (const QString link = linkIn(arguments); !link.isEmpty()) {
            core.send({{u"do"_s, u"open_link"_s}, {u"link"_s, link}});
        }
    };
    if (service) {
        QObject::connect(service.get(), &KDBusService::activateRequested, &desktop, [&](const QStringList &arguments, const QString &folder) {
            // Without arguments the desktop asks for the window
            parser.parse(arguments.isEmpty() ? QStringList{u"whatslight"_s} : arguments);
            if (parser.isSet(quit))
                return QCoreApplication::quit();
            if (parser.isSet(lock)) {
                Q_EMIT desktop.lockRequested();
                return;
            }
            if (parser.isSet(toggle)) {
                Q_EMIT desktop.toggleRequested();
                return;
            }
            if (parser.isSet(call)) {
                Q_EMIT desktop.callKeyPressed(parser.value(call));
                return;
            }
            if (!parser.isSet(hidden))
                desktop.raise();
            open(parser.positionalArguments(), folder);
        });
        QObject::connect(service.get(), &KDBusService::openRequested, &desktop, [&](const QList<QUrl> &urls) {
            desktop.raise();
            if (const QString link = linkIn(QUrl::toStringList(urls)); !link.isEmpty())
                core.send({{u"do"_s, u"open_link"_s}, {u"link"_s, link}});
        });
    }
    open(parser.positionalArguments(), QDir::currentPath());
    if (!parser.isSet(hidden))
        window->show();

#ifdef WHATSLIGHT_DEVELOPMENT
    if (parser.isSet(script) || parser.isSet(grab)) {
        auto *hand = new Hand(window, &app);
        auto *timer = new QTimer(window);
        QObject::connect(timer, &QTimer::timeout, window, [&, hand, timer] {
            // Starts once the core has told everything
            if (core.state()->value(u"link"_s).isNull() || core.state()->value(u"settings"_s).isNull())
                return;
            timer->stop();
            hand->wait(200);
            if (parser.isSet(script))
                hand->run(&engine, parser.value(script));
            if (parser.isSet(grab)) {
                hand->wait(parser.value(wait).toInt());
                hand->picture(parser.value(grab));
            }
            QCoreApplication::exit(hand->failed() ? 1 : 0);
        });
        timer->start(20);
    }
#endif
    const int result = app.exec();
    // Before the window goes
    chatWindows.reset();
    place.reset();
    window->hide();
    core.stop();
    if (service)
        Installation::announceStart(true);
    if (desktop.restarting()) {
        // Otherwise the new one would only wake this one, and keep its zoom
        if (service)
            service->unregister();
        WindowPlace::letGo();
        if (zoomed)
            qunsetenv("QT_SCALE_FACTOR");
        const QStringList arguments = madeUp                  ? QCoreApplication::arguments().mid(1)
            : desktop.restartsHidden() ? QStringList{u"--hidden"_s}
                                       : QStringList();
        QProcess::startDetached(Installation::program(), arguments);
    }
    return result;
}
