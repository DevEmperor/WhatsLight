#include "mediakeys.h"

#include "callsession.h"

#include <QDBusAbstractAdaptor>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusObjectPath>

using namespace Qt::StringLiterals;

namespace {
const QString objectPath = u"/org/mpris/MediaPlayer2"_s;
const QString serviceName = u"org.mpris.MediaPlayer2.whatslight"_s;

class Root : public QDBusAbstractAdaptor
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.mpris.MediaPlayer2")
    Q_PROPERTY(bool CanQuit READ no CONSTANT)
    Q_PROPERTY(bool CanRaise READ yes CONSTANT)
    Q_PROPERTY(bool HasTrackList READ no CONSTANT)
    Q_PROPERTY(QString Identity READ identity CONSTANT)
    Q_PROPERTY(QString DesktopEntry READ desktopEntry CONSTANT)
    Q_PROPERTY(QStringList SupportedUriSchemes READ nothing CONSTANT)
    Q_PROPERTY(QStringList SupportedMimeTypes READ nothing CONSTANT)

public:
    explicit Root(MediaKeys *keys)
        : QDBusAbstractAdaptor(keys)
        , m_keys(keys)
    {
    }
    bool yes() const { return true; }
    bool no() const { return false; }
    QString identity() const { return u"WhatsLight"_s; }
    QString desktopEntry() const { return u"net.devemperor.whatslight"_s; }
    QStringList nothing() const { return {}; }

public Q_SLOTS:
    void Raise() { Q_EMIT m_keys->raised(); }
    void Quit() {}

private:
    MediaKeys *m_keys;
};

class Player : public QDBusAbstractAdaptor
{
    Q_OBJECT
    Q_CLASSINFO("D-Bus Interface", "org.mpris.MediaPlayer2.Player")
    Q_PROPERTY(QString PlaybackStatus READ status)
    Q_PROPERTY(double Rate READ one WRITE ignore)
    Q_PROPERTY(double MinimumRate READ one CONSTANT)
    Q_PROPERTY(double MaximumRate READ one CONSTANT)
    Q_PROPERTY(double Volume READ one WRITE ignore)
    Q_PROPERTY(QVariantMap Metadata READ metadata)
    Q_PROPERTY(qlonglong Position READ position)
    Q_PROPERTY(bool CanGoNext READ no CONSTANT)
    Q_PROPERTY(bool CanGoPrevious READ no CONSTANT)
    Q_PROPERTY(bool CanPlay READ yes CONSTANT)
    Q_PROPERTY(bool CanPause READ yes CONSTANT)
    Q_PROPERTY(bool CanSeek READ yes CONSTANT)
    Q_PROPERTY(bool CanControl READ yes CONSTANT)

public:
    explicit Player(MediaKeys *keys)
        : QDBusAbstractAdaptor(keys)
        , m_keys(keys)
    {
    }
    QString status() const { return m_keys->voice().isEmpty() ? u"Stopped"_s : m_keys->paused() ? u"Paused"_s : u"Playing"_s; }
    double one() const { return 1; }
    void ignore(double) {}
    QVariantMap metadata() const { return m_keys->metadata(); }
    // The interface counts in millionths of a second
    qlonglong position() const { return m_keys->position() * 1000; }
    bool yes() const { return true; }
    bool no() const { return false; }

public Q_SLOTS:
    void Next() {}
    void Previous() {}
    void OpenUri(const QString &) {}
    void PlayPause() { Q_EMIT m_keys->toggled(); }
    void Play()
    {
        if (m_keys->paused())
            Q_EMIT m_keys->toggled();
    }
    void Pause()
    {
        if (!m_keys->paused())
            Q_EMIT m_keys->toggled();
    }
    void Stop() { Q_EMIT m_keys->stopped(); }
    void Seek(qlonglong offset) { m_keys->seek(m_keys->position() + offset / 1000); }
    void SetPosition(const QDBusObjectPath &, qlonglong position) { m_keys->seek(position / 1000); }

Q_SIGNALS:
    void Seeked(qlonglong position);

private:
    MediaKeys *m_keys;
};
} // namespace

MediaKeys::MediaKeys(QObject *parent)
    : QObject(parent)
    , m_session(new CallSession(this))
{
    new Root(this);
    new Player(this);
}

MediaKeys::~MediaKeys()
{
    show(false);
}

void MediaKeys::setVoice(const QVariantMap &voice)
{
    if (m_voice == voice)
        return;
    const QVariantMap before = std::exchange(m_voice, voice);
    if (voice.isEmpty() != !m_shown)
        show(!voice.isEmpty());
    if (!voice.isEmpty() && !paused())
        m_session->start(false, m_pauseOthers);
    else
        m_session->end();
    // The position is only told when somebody asks for it
    const auto differs = [&](const QString &key) { return before.value(key) != voice.value(key); };
    if (m_shown && (differs(u"paused"_s) || differs(u"message"_s) || differs(u"total"_s))) {
        QDBusMessage signal =
            QDBusMessage::createSignal(objectPath, u"org.freedesktop.DBus.Properties"_s, u"PropertiesChanged"_s);
        signal << u"org.mpris.MediaPlayer2.Player"_s
               << QVariantMap{{u"PlaybackStatus"_s, paused() ? u"Paused"_s : u"Playing"_s}, {u"Metadata"_s, metadata()}}
               << QStringList();
        QDBusConnection::sessionBus().send(signal);
    }
    Q_EMIT changed();
}

QVariantMap MediaKeys::metadata() const
{
    if (m_voice.isEmpty())
        return {};
    const QString person = m_voice.value(u"person"_s).toString();
    QVariantMap data{{u"mpris:trackid"_s, QVariant::fromValue(QDBusObjectPath(u"/net/devemperor/whatslight/voice"_s))},
                     {u"mpris:length"_s, total() * 1000},
                     {u"xesam:title"_s, tr("Voice message")}};
    if (!person.isEmpty())
        data.insert(u"xesam:artist"_s, QStringList{person});
    return data;
}

void MediaKeys::seek(qint64 position)
{
    if (total() > 0)
        Q_EMIT sought(qBound(0.0, double(position) / double(total()), 1.0));
}

void MediaKeys::show(bool on)
{
    if (m_shown == on)
        return;
    m_shown = on;
    auto bus = QDBusConnection::sessionBus();
    if (on) {
        bus.registerObject(objectPath, this, QDBusConnection::ExportAdaptors);
        bus.registerService(serviceName);
    } else {
        bus.unregisterService(serviceName);
        bus.unregisterObject(objectPath);
    }
}

#include "mediakeys.moc"
