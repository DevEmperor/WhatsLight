// whatslight-benchmark: measures and checks the message list with a very long made-up chat
#include "benchmark.h"
#include "core.h"
#include "demochat.h"
#include "demoimages.h"
#include "desktop.h"
#include "pictureprovider.h"
#include "timelineview.h"

#include <QApplication>
#include <QCommandLineParser>
#include <QFont>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickView>
#include <QTemporaryDir>
#include <QTimer>

using namespace Qt::StringLiterals;

int main(int argc, char *argv[])
{
    QQuickStyle::setStyle(u"Basic"_s);
    QApplication app(argc, argv);
    QCommandLineParser parser;
    parser.addHelpOption();
    const QCommandLineOption messages(u"messages"_s, u"Length of the chat"_s, u"count"_s, u"50000"_s);
    const QCommandLineOption grab(u"grab"_s, u"Save a picture and quit"_s, u"file"_s);
    parser.addOptions({messages, grab});
    parser.process(app);

    QFont font;
    font.setFamilies({u"Segoe UI"_s, u"Helvetica"_s, u"Arial"_s, u"sans-serif"_s});
    QApplication::setFont(font);

    QTemporaryDir folder;
    writeDemoPhotos(folder.path(), 24);
    DemoChat chat(qMax(1, parser.value(messages).toInt()), folder.path());
    // Never started, so nothing is asked for
    Core core(nullptr);
    Desktop desktop(nullptr);
    desktop.setOutside(false);

    QQuickView window;
    auto *pictures = new PictureProvider;
    window.engine()->addImageProvider(u"picture"_s, pictures);
    window.setResizeMode(QQuickView::SizeRootObjectToView);
    window.setInitialProperties({{u"source"_s, QVariant::fromValue(static_cast<TimelineSource *>(&chat))}});
    window.loadFromModule("WhatsLight", "Conversation");
    auto *view = window.rootObject() ? window.rootObject()->findChild<TimelineView *>(u"timeline"_s) : nullptr;
    if (!view)
        return 1;
    window.resize(1280, 800);
    window.show();
    if (parser.isSet(grab)) {
        QTimer::singleShot(900, &window, [&] { QCoreApplication::exit(window.grabWindow().save(parser.value(grab)) ? 0 : 1); });
    } else {
        auto *task = new Benchmark(&window, view, &chat, &window);
        QTimer::singleShot(300, task, [task] { task->start(); });
    }
    const int result = app.exec();
    window.hide();
    pictures->stop();
    return result;
}
