#include "demo/benchmark.h"
#include "demo/demochat.h"
#include "demo/demoimages.h"
#include "timeline/timelineview.h"

#include <QCommandLineParser>
#include <QFont>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QTimer>

using namespace Qt::StringLiterals;

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
    QGuiApplication::setApplicationName(u"homilia"_s);
    QGuiApplication::setApplicationDisplayName(u"Homilia"_s);
    QGuiApplication::setApplicationVersion(QStringLiteral(HOMILIA_VERSION));
    QGuiApplication::setDesktopFileName(u"net.devemperor.homilia"_s);

    QCommandLineParser parser;
    parser.addHelpOption();
    parser.addVersionOption();
    const QCommandLineOption messages(u"messages"_s, u"Length of the made-up chat"_s, u"count"_s, u"50000"_s);
    const QCommandLineOption theme(u"theme"_s, u"light or dark instead of the system setting"_s, u"name"_s);
    const QCommandLineOption size(u"size"_s, u"Size of the window"_s, u"width x height"_s);
    const QCommandLineOption row(u"row"_s, u"Message to show first"_s, u"number"_s);
    const QCommandLineOption grab(u"grab"_s, u"Save a picture of the window and quit"_s, u"file"_s);
    const QCommandLineOption benchmark(u"benchmark"_s, u"Measure and check the message list and quit"_s);
    parser.addOptions({messages, theme, size, row, grab, benchmark});
    parser.process(app);

    // The order of WhatsApp Web, the first font that is installed counts
    QFont font;
    font.setFamilies({u"Segoe UI"_s, u"Helvetica"_s, u"Arial"_s, u"sans-serif"_s});
    QGuiApplication::setFont(font);

    DemoChat chat(qMax(1, parser.value(messages).toInt()));
    QQmlApplicationEngine engine;
    auto *images = new DemoImages;
    engine.addImageProvider(u"demo"_s, images);
    QObject::connect(&app, &QCoreApplication::aboutToQuit, [images] { images->stop(); });
    engine.setInitialProperties({{u"chat"_s, QVariant::fromValue(static_cast<TimelineSource *>(&chat))},
                                 {u"themeName"_s, parser.value(theme)}});
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); },
                     Qt::QueuedConnection);
    engine.loadFromModule("Homilia", "Main");
    auto *window = engine.rootObjects().isEmpty() ? nullptr : qobject_cast<QQuickWindow *>(engine.rootObjects().first());
    if (!window)
        return 1;
    if (const QStringList parts = parser.value(size).split(u'x'); parts.size() == 2)
        window->resize(parts[0].toInt(), parts[1].toInt());
    auto *view = window->findChild<TimelineView *>(u"timeline"_s);
    if (parser.isSet(row))
        view->showRow(parser.value(row).toInt());
    window->show();

    if (parser.isSet(grab)) {
        QTimer::singleShot(900, window, [window, file = parser.value(grab)] {
            QCoreApplication::exit(window->grabWindow().save(file) ? 0 : 1);
        });
    } else if (parser.isSet(benchmark)) {
        auto *task = new Benchmark(window, view, &chat, window);
        QTimer::singleShot(300, task, [task] { task->start(); });
    }
    return app.exec();
}
