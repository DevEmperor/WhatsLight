#pragma once

#include <QObject>
#include <QVariantMap>
#include <qqmlregistration.h>

class CallSession;

// Lets the media keys and the desktop's player control a voice message, for as long as there is one to hear
class MediaKeys : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    // {message, person, paused, position, total}, times in milliseconds. Empty if nothing plays.
    Q_PROPERTY(QVariantMap voice READ voice WRITE setVoice NOTIFY changed)
    // Music of other programs stops meanwhile
    Q_PROPERTY(bool pauseOthers MEMBER m_pauseOthers NOTIFY changed)

public:
    explicit MediaKeys(QObject *parent = nullptr);
    ~MediaKeys() override;

    QVariantMap voice() const { return m_voice; }
    void setVoice(const QVariantMap &voice);

    bool paused() const { return m_voice.value(QStringLiteral("paused")).toBool(); }
    qint64 position() const { return m_voice.value(QStringLiteral("position")).toLongLong(); }
    qint64 total() const { return m_voice.value(QStringLiteral("total")).toLongLong(); }
    QVariantMap metadata() const;
    void seek(qint64 position);

Q_SIGNALS:
    void changed();
    void raised();
    void toggled();
    void stopped();
    // 0 to 1
    void sought(double to);

private:
    void show(bool on);

    QVariantMap m_voice;
    bool m_pauseOthers = true;
    bool m_shown = false;
    CallSession *m_session;
};
