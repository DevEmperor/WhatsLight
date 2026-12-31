// What the app asks of the desktop and hears from it, against made-up services on a bus of its own.
// Run it with: tools/headless.sh ~/.cache/whatslight-dev/app/whatslight-desktop-test

#include "callsession.h"
#include "glide.h"
#include "globalkeys.h"
#include "guard.h"
#include "installation.h"
#include "mediakeys.h"
#include "outbox.h"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusContext>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusReply>
#include <QProcess>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTemporaryFile>
#include <QTest>
#include <QWheelEvent>
#include <QWindow>
#include <algorithm>
#include <numeric>

using namespace Qt::StringLiterals;

// The tests do not run from an AppImage
QString Installation::tool(const QString &name)
{
    return name;
}

class Player : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.mpris.MediaPlayer2.Player")
    Q_PROPERTY(QString PlaybackStatus MEMBER status)

public:
    QString status;

public Q_SLOTS:
    void Pause() { status = u"Paused"_s; }
    void Play() { status = u"Playing"_s; }
};

class Request : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.freedesktop.portal.Request")

public:
    int closed = 0;

public Q_SLOTS:
    void Close() { ++closed; }
};

class Portal : public QObject, protected QDBusContext
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.freedesktop.portal.Inhibit")

public:
    QList<uint> flags;
    bool broken = false;

public Q_SLOTS:
    QDBusObjectPath Inhibit(const QString &, uint wanted, const QVariantMap &)
    {
        if (broken) {
            sendErrorReply(QDBusError::NotSupported);
            return {};
        }
        flags += wanted;
        return QDBusObjectPath(u"/request"_s);
    }
};

class ScreenSaver : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.freedesktop.ScreenSaver")

public:
    int held = 0;

public Q_SLOTS:
    uint Inhibit(const QString &, const QString &)
    {
        ++held;
        return 7;
    }
    void UnInhibit(uint cookie)
    {
        if (cookie == 7)
            --held;
    }
};

class Listener : public QObject
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "net.devemperor.whatslight.Test")

Q_SIGNALS:
    void heard(bool above);

public Q_SLOTS:
    void tell(bool above) { Q_EMIT heard(above); }
};

class DesktopTest : public QObject
{
    Q_OBJECT

    static constexpr auto everything = QDBusConnection::ExportAllSlots | QDBusConnection::ExportAllProperties;
    Player m_music, m_film;
    Request m_request;
    Portal m_portal;
    ScreenSaver m_saver;

    static QDBusConnection offer(const QString &name, const QString &path, QObject *object)
    {
        QDBusConnection bus = QDBusConnection::connectToBus(QDBusConnection::SessionBus, name);
        if (!bus.registerObject(path, object, everything) || !bus.registerService(name))
            qFatal("cannot offer %s", qPrintable(name));
        return bus;
    }

private Q_SLOTS:
    void initTestCase()
    {
        offer(u"org.mpris.MediaPlayer2.music"_s, u"/org/mpris/MediaPlayer2"_s, &m_music);
        offer(u"org.mpris.MediaPlayer2.film"_s, u"/org/mpris/MediaPlayer2"_s, &m_film);
        offer(u"org.freedesktop.portal.Desktop"_s, u"/org/freedesktop/portal/desktop"_s, &m_portal)
            .registerObject(u"/request"_s, &m_request, everything);
        offer(u"org.freedesktop.ScreenSaver"_s, u"/org/freedesktop/ScreenSaver"_s, &m_saver);
    }

    void init()
    {
        m_music.status = u"Playing"_s;
        m_film.status = u"Paused"_s;
        m_request.closed = 0;
        m_portal.flags.clear();
        m_portal.broken = false;
    }

    void onlyWhatPlayedGoesOnAfterwards()
    {
        CallSession session;
        session.start(false, true);
        QTRY_COMPARE(m_music.status, u"Paused"_s);
        QTest::qWait(50);
        session.end();
        QTRY_COMPARE(m_music.status, u"Playing"_s);
        QTest::qWait(50);
        QCOMPARE(m_film.status, u"Paused"_s);
    }

    void musicPlaysOnWithoutTheSetting()
    {
        CallSession session;
        session.start(false, false);
        QTest::qWait(100);
        QCOMPARE(m_music.status, u"Playing"_s);
    }

    void musicThatWasStoppedMeanwhileStaysSilent()
    {
        CallSession session;
        session.start(false, true);
        QTRY_COMPARE(m_music.status, u"Paused"_s);
        QTest::qWait(50);
        m_music.status = u"Stopped"_s;
        session.end();
        QTest::qWait(100);
        QCOMPARE(m_music.status, u"Stopped"_s);
    }

    void theScreenStaysOnOnlyForAPicture()
    {
        CallSession session;
        session.start(false, false);
        QTRY_COMPARE(m_portal.flags, QList<uint>{4});
        QTest::qWait(50);
        session.start(true, false);
        QTRY_COMPARE(m_portal.flags, (QList<uint>{4, 12}));
        QTRY_COMPARE(m_request.closed, 1);
        // Nothing changed, so nobody is asked again
        session.start(true, false);
        QTest::qWait(50);
        QCOMPARE(m_portal.flags.size(), 2);
        session.end();
        QTRY_COMPARE(m_request.closed, 2);
    }

    void aCallThatEndsAtOnceLeavesNothingBehind()
    {
        CallSession session;
        session.start(true, true);
        session.end();
        QTRY_COMPARE(m_request.closed, 1);
        QTest::qWait(50);
        QCOMPARE(m_music.status, u"Playing"_s);
    }

    void withoutAPortalTheScreenSaverIsAsked()
    {
        m_portal.broken = true;
        CallSession session;
        session.start(true, false);
        QTRY_COMPARE(m_saver.held, 1);
        QTest::qWait(50);
        session.end();
        QTRY_COMPARE(m_saver.held, 0);
    }

    void mediaKeysControlAVoiceMessage()
    {
        const QString service = u"org.mpris.MediaPlayer2.whatslight"_s;
        const auto ask = [&](const QString &interface, const QString &method, const QVariantList &arguments) {
            QDBusMessage call = QDBusMessage::createMethodCall(service, u"/org/mpris/MediaPlayer2"_s, interface, method);
            call.setArguments(arguments);
            return QDBusConnection::connectToBus(QDBusConnection::SessionBus, u"keys"_s).call(call, QDBus::BlockWithGui);
        };
        const auto value = [&](const QString &name) {
            const QDBusReply<QVariant> reply =
                ask(u"org.freedesktop.DBus.Properties"_s, u"Get"_s, {u"org.mpris.MediaPlayer2.Player"_s, name});
            return reply.isValid() ? reply.value() : QVariant();
        };
        const auto press = [&](const QString &key, const QVariantList &arguments = {}) {
            ask(u"org.mpris.MediaPlayer2.Player"_s, key, arguments);
        };

        MediaKeys keys;
        QSignalSpy toggled(&keys, &MediaKeys::toggled), stopped(&keys, &MediaKeys::stopped), sought(&keys, &MediaKeys::sought);
        QVERIFY(!value(u"PlaybackStatus"_s).isValid());

        QVariantMap voice{{u"message"_s, u"1"_s}, {u"person"_s, u"Emma"_s}, {u"paused"_s, false}, {u"position"_s, 2000}, {u"total"_s, 10'000}};
        keys.setVoice(voice);
        QCOMPARE(value(u"PlaybackStatus"_s), u"Playing"_s);
        QCOMPARE(value(u"Position"_s).toLongLong(), 2'000'000);
        const auto about = qdbus_cast<QVariantMap>(value(u"Metadata"_s));
        QCOMPARE(about.value(u"mpris:length"_s).toLongLong(), 10'000'000);
        QCOMPARE(about.value(u"xesam:artist"_s).toStringList(), QStringList{u"Emma"_s});
        QTRY_COMPARE(m_music.status, u"Paused"_s);
        QTest::qWait(50);

        // "Play" does nothing while it plays
        press(u"Play"_s);
        QCOMPARE(toggled.size(), 0);
        press(u"PlayPause"_s);
        QCOMPARE(toggled.size(), 1);
        press(u"Seek"_s, {3'000'000LL});
        QCOMPARE(sought.size(), 1);
        QCOMPARE(sought.first().first().toDouble(), 0.5);
        press(u"Stop"_s);
        QCOMPARE(stopped.size(), 1);

        voice[u"paused"_s] = true;
        keys.setVoice(voice);
        QCOMPARE(value(u"PlaybackStatus"_s), u"Paused"_s);
        QTRY_COMPARE(m_music.status, u"Playing"_s);
        keys.setVoice({});
        QVERIFY(!value(u"PlaybackStatus"_s).isValid());
    }

    void theAppLocksAfterAWhileAndWithTheScreen()
    {
        Guard guard;
        QSignalSpy expired(&guard, &Guard::expired);
        guard.setSeconds(1);
        QTest::qWait(1200);
        QCOMPARE(expired.size(), 0);
        guard.setOn(true);
        QWindow window;
        window.resize(100, 100);
        window.show();
        QVERIFY(QTest::qWaitForWindowExposed(&window));
        // A key puts it off
        QTest::qWait(700);
        QTest::keyClick(&window, Qt::Key_A);
        QTest::qWait(600);
        QCOMPARE(expired.size(), 0);
        QTRY_COMPARE(expired.size(), 1);

        guard.setSeconds(0);
        QTest::qWait(1200);
        QCOMPARE(expired.size(), 1);
        QDBusMessage locked = QDBusMessage::createSignal(u"/org/freedesktop/ScreenSaver"_s, u"org.freedesktop.ScreenSaver"_s, u"ActiveChanged"_s);
        locked << false;
        auto bus = QDBusConnection::connectToBus(QDBusConnection::SessionBus, u"org.freedesktop.ScreenSaver"_s);
        bus.send(locked);
        QTest::qWait(100);
        QCOMPARE(expired.size(), 1);
        locked.setArguments({true});
        bus.send(locked);
        QTRY_COMPARE(expired.size(), 2);
        guard.setOn(false);
        bus.send(locked);
        QTest::qWait(100);
        QCOMPARE(expired.size(), 2);
    }

    // KWin brings the service along. Its settings are those of the invisible screen, see tools/headless.sh.
    void globalKeysAreOfferedWithoutAKey()
    {
        if (qEnvironmentVariable("SCREEN") == u"none"_s)
            QSKIP("KWin keeps the keys, and it does not run without a graphics card");
        QVERIFY(qEnvironmentVariable("XDG_CONFIG_HOME").startsWith(qEnvironmentVariable("XDG_RUNTIME_DIR")));
        // An installed WhatsLight has the key for the window in a file, see tests/window.sh. The one of this computer is
        // in the folder of the system or in that of the user
        const QByteArray folders = qgetenv("XDG_DATA_DIRS"), own = qgetenv("XDG_DATA_HOME");
        qputenv("XDG_DATA_DIRS", qgetenv("XDG_RUNTIME_DIR"));
        qputenv("XDG_DATA_HOME", qgetenv("XDG_RUNTIME_DIR"));
        const auto back = qScopeGuard([&] {
            folders.isEmpty() ? qunsetenv("XDG_DATA_DIRS") : qputenv("XDG_DATA_DIRS", folders);
            own.isEmpty() ? qunsetenv("XDG_DATA_HOME") : qputenv("XDG_DATA_HOME", own);
        });
        const auto ask = [](const QString &path, const QString &interface, const QString &method, const QVariantList &arguments) {
            QDBusMessage message = QDBusMessage::createMethodCall(u"org.kde.kglobalaccel"_s, path, interface, method);
            message.setArguments(arguments);
            return QDBusConnection::sessionBus().call(message, QDBus::BlockWithGui);
        };
        const QString path = u"/component/net_devemperor_whatslight"_s;
        const QString component = u"org.kde.kglobalaccel.Component"_s;
        const auto names = [&] { return QDBusReply<QStringList>(ask(path, component, u"shortcutNames"_s, {})).value(); };

        GlobalKeys keys;
        QTRY_VERIFY(keys.available());
        QVERIFY(names().isEmpty());
        keys.setWanted(true);
        QTRY_COMPARE(names().size(), 4);
        for (const QString &name : {u"show"_s, u"mute"_s, u"accept"_s, u"end"_s}) {
            QVERIFY(names().contains(name));
            const QStringList id = {u"net.devemperor.whatslight"_s, name, {}, {}};
            const auto taken = qdbus_cast<QList<int>>(
                ask(u"/kglobalaccel"_s, u"org.kde.KGlobalAccel"_s, u"shortcut"_s, {id}).arguments().value(0));
            QVERIFY(std::ranges::all_of(taken, [](int key) { return key == 0; }));
        }
        QSignalSpy pressed(&keys, &GlobalKeys::pressed);
        ask(path, component, u"invokeShortcut"_s, {u"mute"_s});
        QTRY_COMPARE(pressed.size(), 1);
        QCOMPARE(pressed.first().first().toString(), u"mute"_s);
    }

    // Goes on until it rests: the way of every frame, 165 of them in a second
    static QList<double> ways(Glide &glide)
    {
        QList<double> all;
        while (glide.moving() && all.size() < 2000)
            all += glide.step(1 / 165.0);
        return all;
    }
    static bool turn(Glide &glide, int notches)
    {
        return glide.take(QWheelEvent({}, {}, {}, QPoint(0, 120 * notches), Qt::NoButton, {}, Qt::NoScrollPhase, false));
    }
    static bool swipe(Glide &glide, int pixels, int events, quint64 &time, bool letGo = true)
    {
        for (int i = 0; i < events; ++i) {
            QWheelEvent event({}, {}, QPoint(0, pixels), QPoint(0, pixels * 8), Qt::NoButton, {}, i ? Qt::ScrollUpdate : Qt::ScrollBegin, false);
            event.setTimestamp(time += 7);
            if (!glide.take(event))
                return false;
            glide.step(0.007);
        }
        QWheelEvent end({}, {}, {}, {}, Qt::NoButton, {}, Qt::ScrollEnd, false);
        end.setTimestamp(time += letGo ? 8 : 300);
        return glide.take(end);
    }

    void theWheelStartsAndEndsSoftly()
    {
        Glide glide;
        QVERIFY(turn(glide, -1));
        const QList<double> all = ways(glide);
        QVERIFY(std::abs(std::accumulate(all.begin(), all.end(), 0.0) - 200) < 0.01);
        const double fastest = *std::max_element(all.begin(), all.end());
        QVERIFY(all.first() < fastest / 3);
        QVERIFY(all.last() < 1);
        // Never back, and no jump from one frame to the next
        for (int i = 1; i < all.size(); ++i) {
            QVERIFY(all[i] >= 0);
            QVERIFY(std::abs(all[i] - all[i - 1]) < fastest * 0.35);
        }
        QVERIFY(all.size() < 165 * 0.8);
    }

    void turningOnOnlyMovesTheGoal()
    {
        Glide glide;
        double way = 0;
        double before = 0;
        for (int notch = 0; notch < 5; ++notch) {
            QVERIFY(turn(glide, -1));
            for (int frame = 0; frame < 10; ++frame) {
                const double step = glide.step(1 / 165.0);
                QVERIFY(std::abs(step - before) < 3);
                way += before = step;
            }
        }
        const QList<double> rest = ways(glide);
        QVERIFY(std::abs(std::accumulate(rest.begin(), rest.end(), way) - 1000) < 0.01);
    }

    void turningBackActsAtOnce()
    {
        Glide glide;
        for (int notch = 0; notch < 5; ++notch)
            turn(glide, -1);
        for (int frame = 0; frame < 10; ++frame)
            glide.step(1 / 165.0);
        turn(glide, 1);
        const QList<double> all = ways(glide);
        const auto back = std::find_if(all.begin(), all.end(), [](double step) { return step < 0; });
        QVERIFY(back - all.begin() < 165 / 10);
        QVERIFY(std::accumulate(all.begin(), all.end(), 0.0) < -190);
    }

    void aSwipeGoesOnAndRunsOut()
    {
        Glide glide;
        quint64 time = 1000;
        QVERIFY(swipe(glide, -10, 12, time));
        QVERIFY(glide.moving());
        QList<double> all = ways(glide);
        const double first = std::accumulate(all.begin(), all.end(), 0.0);
        QVERIFY(first > 600);
        // The last frame takes the rest of a pixel along
        QVERIFY(std::is_sorted(all.begin() + 60, all.end() - 1, std::greater()));
        QVERIFY(all.last() < 1);

        // A second one right after it goes further
        swipe(glide, -10, 12, time);
        for (int frame = 0; frame < 20; ++frame)
            glide.step(1 / 165.0);
        swipe(glide, -10, 12, time);
        all = ways(glide);
        QVERIFY(std::accumulate(all.begin(), all.end(), 0.0) > first * 1.2);
    }

    void fingersThatRestHoldThePage()
    {
        Glide glide;
        quint64 time = 1000;
        swipe(glide, -10, 12, time, false);
        const QList<double> all = ways(glide);
        QVERIFY(std::accumulate(all.begin(), all.end(), 0.0) < 200);
    }

    void sidewaysIsForSomethingElse()
    {
        Glide glide;
        const QWheelEvent event({}, {}, QPoint(12, 3), QPoint(96, 24), Qt::NoButton, {}, Qt::ScrollBegin, false);
        QVERIFY(!glide.take(event));
        QVERIFY(!glide.moving());
        QVERIFY(glide.take(event, true));
    }

    void aWindowStaysInFront()
    {
        Listener listener;
        offer(u"net.devemperor.whatslight.Test"_s, u"/"_s, &listener);
        if (qEnvironmentVariable("SCREEN") == u"none"_s)
            QSKIP("KWin is asked for it, and it does not run without a graphics card");
        QWindow window, other;
        window.setTitle(u"Emma \"the <b>best</b>\" \\ Clarke"_s);
        other.setTitle(u"WhatsLight"_s);
        window.resize(300, 200);
        other.resize(300, 200);
        window.show();
        other.show();
        QVERIFY(QTest::qWaitForWindowExposed(&window) && QTest::qWaitForWindowExposed(&other));

        const auto above = [&](const QString &start) -> std::optional<bool> {
            QTemporaryFile file;
            if (!file.open())
                return {};
            file.write("for (const window of workspace.windowList())\n    if (window.caption.startsWith('" + start.toUtf8()
                       + "'))\n        callDBus('net.devemperor.whatslight.Test', '/', 'net.devemperor.whatslight.Test', "
                         "'tell', window.keepAbove);\n");
            file.flush();
            QSignalSpy heard(&listener, &Listener::heard);
            const auto call = [](const QString &path, const QString &interface, const QString &method, const QVariantList &arguments) {
                QDBusMessage message = QDBusMessage::createMethodCall(u"org.kde.KWin"_s, path, interface, method);
                message.setArguments(arguments);
                return QDBusConnection::sessionBus().call(message, QDBus::BlockWithGui);
            };
            static int count = 0;
            const QString name = u"question%1"_s.arg(++count);
            const QDBusReply<int> id = call(u"/Scripting"_s, u"org.kde.kwin.Scripting"_s, u"loadScript"_s, {file.fileName(), name});
            call(u"/Scripting/Script%1"_s.arg(id.value()), u"org.kde.kwin.Script"_s, u"run"_s, {});
            if (heard.isEmpty() && !heard.wait(3000))
                return {};
            return heard.first().first().toBool();
        };
        QCOMPARE(above(u"Emma"_s), std::optional(false));
        CallSession::keepAbove(&window, true);
        QTRY_COMPARE(above(u"Emma"_s), std::optional(true));
        QCOMPARE(above(u"WhatsLight"_s), std::optional(false));
        CallSession::keepAbove(&window, false);
        QTRY_COMPARE(above(u"Emma"_s), std::optional(false));
    }

    // Every phone plays H.264 with AAC. What else can be in an MP4 has to be converted first
    void everyPhoneCanPlayAVideo_data()
    {
        QTest::addColumn<QString>("name");
        QTest::addColumn<QString>("made"); // how ffmpeg makes it
        QTest::addColumn<bool>("same");    // it can go as it is

        const QString good = u"-pix_fmt yuv420p -c:v libx264"_s;
        QTest::newRow("H.264") << u"a.mp4"_s << good + u" -c:a aac"_s << true;
        QTest::newRow("without sound") << u"a.mp4"_s << good + u" -an"_s << true;
        QTest::newRow("VP9 as in videos from the web") << u"a.mp4"_s << u"-pix_fmt yuv420p -c:v libvpx-vp9 -deadline realtime -cpu-used 8 -c:a aac"_s << false;
        QTest::newRow("ten bits") << u"a.mp4"_s << u"-pix_fmt yuv420p10le -c:v libx264 -c:a aac"_s << false;
        QTest::newRow("HDR") << u"a.mp4"_s << u"-vf format=yuv420p10le,setparams=color_primaries=bt2020:color_trc=arib-std-b67:colorspace=bt2020nc -c:v libx264 -c:a aac"_s << false;
        QTest::newRow("another sound") << u"a.mp4"_s << good + u" -c:a libopus"_s << false;
        QTest::newRow("in many parts") << u"a.mp4"_s << good + u" -c:a aac -movflags frag_keyframe+empty_moov"_s << false;
        QTest::newRow("another ending") << u"a.m4v"_s << good + u" -c:a aac -f mp4"_s << false;
        QTest::newRow("another kind of file") << u"a.mkv"_s << good + u" -c:a aac"_s << false;
    }
    void everyPhoneCanPlayAVideo()
    {
        QFETCH(QString, name);
        QFETCH(QString, made);
        QFETCH(bool, same);
        const QTemporaryDir folder;
        const QString path = folder.filePath(name);
        const QStringList source = u"-v error -f lavfi -i testsrc=size=320x240:rate=25:duration=1 -f lavfi -i sine=duration=1"_s.split(u' ');
        QCOMPARE(QProcess::execute(u"ffmpeg"_s, source + made.split(u' ') + QStringList{path}), 0);

        QString error;
        const QString sent = Outbox::video(path, {}, false, &error);
        QCOMPARE(error, QString());
        QCOMPARE(sent == path, same);
        QVERIFY(sent.endsWith(u".mp4"_s));
        QProcess ffprobe;
        ffprobe.start(u"ffprobe"_s, {u"-v"_s, u"error"_s, u"-show_entries"_s, u"stream=codec_name,pix_fmt,color_transfer"_s, u"-of"_s, u"default=nk=1:nw=1"_s, sent});
        QVERIFY(ffprobe.waitForFinished());
        const QByteArrayList inside = ffprobe.readAllStandardOutput().trimmed().split('\n');
        QCOMPARE(inside.value(0), "h264");
        QCOMPARE(inside.value(1), "yuv420p");
        QVERIFY(inside.value(2) != "arib-std-b67");
        QCOMPARE(inside.contains("aac"), !made.endsWith(u"-an"_s));
        QFile file(sent);
        QVERIFY(file.open(QIODevice::ReadOnly));
        QVERIFY(!file.readAll().contains("moof"));
    }

    void tallPicturesStayReadable_data()
    {
        QTest::addColumn<QSize>("size");
        QTest::addColumn<QSize>("sent");
        QTest::newRow("photo") << QSize(4000, 3000) << QSize(1600, 1200);
        QTest::newRow("upright photo") << QSize(3000, 4000) << QSize(1200, 1600);
        QTest::newRow("small") << QSize(300, 200) << QSize(300, 200);
        QTest::newRow("several messages") << QSize(1040, 2116) << QSize(1040, 2116);
        QTest::newRow("screenshot of a phone") << QSize(1080, 2400) << QSize(1080, 2400);
        QTest::newRow("very long") << QSize(1024, 8192) << QSize(512, 4096);
    }
    void tallPicturesStayReadable()
    {
        QFETCH(QSize, size);
        const QTemporaryDir folder;
        const QString path = folder.filePath(u"a.png"_s);
        QImage image(size, QImage::Format_RGB32);
        image.fill(Qt::white);
        QVERIFY(image.save(path));
        const QImage sent(Outbox::picture(path, false));
        QTEST(sent.size(), "sent");
    }

    void whatNobodyCanPlayIsNotSent()
    {
        const QTemporaryDir folder;
        QFile file(folder.filePath(u"a.mp4"_s));
        QVERIFY(file.open(QIODevice::WriteOnly));
        file.write(QByteArray(5000, 'x'));
        file.close();
        QString error;
        QCOMPARE(Outbox::video(file.fileName(), {}, false, &error), QString());
        QVERIFY(!error.isEmpty());
    }
};

QTEST_MAIN(DesktopTest)
#include "desktop.moc"
