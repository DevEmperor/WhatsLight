#pragma once

#include "timelinesource.h"

#include <QPointer>
#include <QVariantList>

// Hands one row to a delegate. When a delegate is reused for another row, only this object is pointed to the new
// row, and a single signal refreshes all bindings.
class MessageData : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(TimelineSource *source READ source WRITE setSource NOTIFY changed)
    Q_PROPERTY(int row READ row WRITE setRow NOTIFY changed)
    Q_PROPERTY(MessageKind::Value kind READ kind NOTIFY changed)
    Q_PROPERTY(MessageStatus::Value status READ status NOTIFY changed)
    Q_PROPERTY(bool outgoing READ outgoing NOTIFY changed)
    Q_PROPERTY(bool firstInGroup READ firstInGroup NOTIFY changed)
    Q_PROPERTY(bool lastInGroup READ lastInGroup NOTIFY changed)
    Q_PROPERTY(bool showAuthor READ showAuthor NOTIFY changed)
    Q_PROPERTY(bool edited READ edited NOTIFY changed)
    Q_PROPERTY(bool starred READ starred NOTIFY changed)
    Q_PROPERTY(bool forwarded READ forwarded NOTIFY changed)
    Q_PROPERTY(bool played READ played NOTIFY changed)
    Q_PROPERTY(int emojiOnly READ emojiOnly NOTIFY changed)
    Q_PROPERTY(int authorColor READ authorColor NOTIFY changed)
    Q_PROPERTY(int quoteColor READ quoteColor NOTIFY changed)
    Q_PROPERTY(int mediaWidth READ mediaWidth NOTIFY changed)
    Q_PROPERTY(int mediaHeight READ mediaHeight NOTIFY changed)
    Q_PROPERTY(int duration READ duration NOTIFY changed)
    Q_PROPERTY(int reactionCount READ reactionCount NOTIFY changed)
    Q_PROPERTY(QString author READ author NOTIFY changed)
    Q_PROPERTY(QString avatar READ avatar NOTIFY changed)
    Q_PROPERTY(QString text READ text NOTIFY changed)
    Q_PROPERTY(QString time READ time NOTIFY changed)
    Q_PROPERTY(QString quoteAuthor READ quoteAuthor NOTIFY changed)
    Q_PROPERTY(QString quoteText READ quoteText NOTIFY changed)
    Q_PROPERTY(QString reactions READ reactions NOTIFY changed)
    Q_PROPERTY(QString media READ media NOTIFY changed)
    Q_PROPERTY(QByteArray waveform READ waveform NOTIFY changed)

public:
    using QObject::QObject;

    TimelineSource *source() const { return m_source; }
    void setSource(TimelineSource *source);
    int row() const { return m_row; }
    void setRow(int row);
    void bind(TimelineSource *source, int row);
    // The row kept its content but moved because rows were added or removed before it
    void moveTo(int row) { m_row = row; }

    const Message &message() const;

    MessageKind::Value kind() const { return message().kind; }
    MessageStatus::Value status() const { return message().status; }
    bool outgoing() const { return message().outgoing; }
    bool firstInGroup() const { return message().firstInGroup; }
    bool lastInGroup() const { return message().lastInGroup; }
    bool showAuthor() const { return message().showAuthor; }
    bool edited() const { return message().edited; }
    bool starred() const { return message().starred; }
    bool forwarded() const { return message().forwarded; }
    bool played() const { return message().played; }
    int emojiOnly() const { return message().emojiOnly; }
    int authorColor() const { return message().authorColor; }
    int quoteColor() const { return message().quoteColor; }
    int mediaWidth() const { return message().mediaWidth; }
    int mediaHeight() const { return message().mediaHeight; }
    int duration() const { return message().duration; }
    int reactionCount() const { return message().reactionCount; }
    QString author() const { return message().author; }
    QString avatar() const { return message().avatar; }
    QString text() const { return message().text; }
    QString time() const { return message().time; }
    QString quoteAuthor() const { return message().quoteAuthor; }
    QString quoteText() const { return message().quoteText; }
    QString reactions() const { return message().reactions; }
    QString media() const { return message().media; }
    QByteArray waveform() const { return message().waveform; }

Q_SIGNALS:
    void changed();

private:
    QPointer<TimelineSource> m_source;
    int m_row = -1;
};
