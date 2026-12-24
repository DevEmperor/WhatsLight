#include "core.h"
#include "demo/demoimages.h"
#include "desktop.h"
#include "pictureprovider.h"

#include <KDBusService>
#include <QApplication>
#include <QCommandLineParser>
#include <QDir>
#include <QFile>
#include <QFont>
#include <QIcon>
#include <QJsonDocument>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QStandardPaths>
#include <QTemporaryDir>
#include <QTimer>

using namespace Qt::StringLiterals;

namespace {
// Qt reads the zoom before the application object exists
void applyZoom()
{
    if (qEnvironmentVariableIsSet("QT_SCALE_FACTOR"))
        return;
    QFile file(QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + u"/homilia/settings.json"_s);
    if (!file.open(QIODevice::ReadOnly))
        return;
    const double zoom = QJsonDocument::fromJson(file.readAll())[u"zoom"].toDouble(1);
    if (zoom >= 0.5 && zoom <= 3 && zoom != 1)
        qputenv("QT_SCALE_FACTOR", QByteArray::number(zoom));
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
} // namespace

int main(int argc, char *argv[])
{
    applyZoom();
    QQuickStyle::setStyle(u"Basic"_s);
    QApplication app(argc, argv);
    QApplication::setApplicationName(u"homilia"_s);
    QApplication::setOrganizationDomain(u"devemperor.net"_s);
    QApplication::setApplicationDisplayName(u"Homilia"_s);
    QApplication::setApplicationVersion(QStringLiteral(HOMILIA_VERSION));
    QApplication::setDesktopFileName(u"net.devemperor.homilia"_s);
    QApplication::setWindowIcon(QIcon(u":/qt/qml/Homilia/icons/app/homilia.svg"_s));
    QApplication::setQuitOnLastWindowClosed(false);

    QCommandLineParser parser;
    parser.setApplicationDescription(u"WhatsApp client for Linux"_s);
    parser.addHelpOption();
    parser.addVersionOption();
    parser.addPositionalArgument(u"link"_s, u"whatsapp:// link to open"_s, u"[link]"_s);
    const QCommandLineOption hidden(u"hidden"_s, u"Start in the tray"_s);
    const QCommandLineOption demo(u"demo"_s, u"Show made-up chats, without any account"_s);
    // For development and pictures of the app
    QCommandLineOption unlinked(u"unlinked"_s, u"Demo: before an account is linked"_s);
    QCommandLineOption theme(u"theme"_s, u"Demo: light or dark"_s, u"name"_s);
    QCommandLineOption size(u"size"_s, u"Demo: size of the window"_s, u"width x height"_s);
    QCommandLineOption script(u"script"_s, u"Demo: file with JavaScript that runs inside the window"_s, u"file"_s);
    QCommandLineOption grab(u"grab"_s, u"Demo: save a picture of the window and quit"_s, u"file"_s);
    QCommandLineOption wait(u"wait"_s, u"Demo: milliseconds before the picture"_s, u"time"_s, u"1500"_s);
    for (QCommandLineOption *option : {&unlinked, &theme, &size, &script, &grab, &wait})
        option->setFlags(QCommandLineOption::HiddenFromHelp);
    parser.addOptions({hidden, demo, unlinked, theme, size, script, grab, wait});
    parser.process(app);
    const bool madeUp = parser.isSet(demo);

    std::unique_ptr<KDBusService> service;
    if (!madeUp)
        service = std::make_unique<KDBusService>(KDBusService::Unique);

    // The order of WhatsApp Web, the first font that is installed counts
    QFont font;
    font.setFamilies({u"Segoe UI"_s, u"Helvetica"_s, u"Arial"_s, u"sans-serif"_s});
    QApplication::setFont(font);

    Core core(nullptr);
    Desktop desktop(nullptr);
    QVariantMap options;
    std::unique_ptr<QTemporaryDir> folder;
    if (madeUp) {
        folder = std::make_unique<QTemporaryDir>();
        writeDemoPictures(folder->path());
        options = {{u"demo"_s, true}, {u"unlinked"_s, parser.isSet(unlinked)}, {u"folder"_s, folder->path()}};
        desktop.setOutside(false);
    }

    QQmlApplicationEngine engine;
    auto *pictures = new PictureProvider;
    engine.addImageProvider(u"picture"_s, pictures);
    QObject::connect(&app, &QCoreApplication::aboutToQuit, [pictures] { pictures->stop(); });
    engine.setInitialProperties({{u"themeName"_s, parser.value(theme)}});
    engine.loadFromModule("Homilia", "Main");
    auto *window = engine.rootObjects().isEmpty() ? nullptr : qobject_cast<QQuickWindow *>(engine.rootObjects().first());
    if (!window)
        return 1;
    desktop.setWindow(window);
    if (const QStringList parts = parser.value(size).split(u'x'); parts.size() == 2)
        window->resize(parts[0].toInt(), parts[1].toInt());
    core.start(options);

    const auto open = [&core](const QStringList &arguments) {
        if (const QString link = linkIn(arguments); !link.isEmpty())
            core.send({{u"do"_s, u"open_link"_s}, {u"link"_s, link}});
    };
    if (service) {
        QObject::connect(service.get(), &KDBusService::activateRequested, &desktop, [&](const QStringList &arguments) {
            desktop.raise();
            open(arguments);
        });
        QObject::connect(service.get(), &KDBusService::openRequested, &desktop, [&](const QList<QUrl> &urls) {
            desktop.raise();
            open(QUrl::toStringList(urls));
        });
    }
    open(app.arguments());
    if (!parser.isSet(hidden))
        window->show();

    if (madeUp && parser.isSet(script)) {
        QTimer::singleShot(600, window, [&engine, window, name = parser.value(script)] {
            QFile file(name);
            if (!file.open(QIODevice::ReadOnly))
                return;
            // The types and names of Main.qml are not visible to it, so the most important ones are handed over
            QJSValue function = engine.evaluate(u"(function(window, Core, Ui, Desktop) {%1\n})"_s.arg(QString::fromUtf8(file.readAll())), name);
            const QJSValue result = function.call({engine.newQObject(window), engine.singletonInstance<QJSValue>("Homilia", "Core"),
                                                   engine.singletonInstance<QJSValue>("Homilia", "Ui"),
                                                   engine.singletonInstance<QJSValue>("Homilia", "Desktop")});
            if (function.isError() || result.isError())
                qWarning().noquote() << (function.isError() ? function : result).toString();
        });
    }
    if (madeUp && parser.isSet(grab)) {
        QTimer::singleShot(parser.value(wait).toInt(), window, [window, file = parser.value(grab)] {
            // The newest window that shows something, for example a call
            QQuickWindow *shown = window;
            for (QWindow *other : QGuiApplication::topLevelWindows()) {
                if (auto *quick = qobject_cast<QQuickWindow *>(other); quick && quick != window && quick->isVisible())
                    shown = quick;
            }
            QCoreApplication::exit(shown->grabWindow().save(file) ? 0 : 1);
        });
    }
    const int result = app.exec();
    window->hide();
    core.stop();
    return result;
}
