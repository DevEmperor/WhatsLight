// What a call asks of the desktop, against made-up services on a bus of its own.
// Run it with: tools/headless.sh ~/.cache/whatslight-dev/app/whatslight-desktop-test

#include "callsession.h"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusContext>
#include <QDBusMessage>
#include <QDBusObjectPath>
#include <QDBusReply>
#include <QSignalSpy>
#include <QTemporaryFile>
#include <QTest>
#include <QWindow>

using namespace Qt::StringLiterals;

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

    void aWindowStaysInFront()
    {
        Listener listener;
        offer(u"net.devemperor.whatslight.Test"_s, u"/"_s, &listener);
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
};

QTEST_MAIN(DesktopTest)
#include "desktop.moc"
