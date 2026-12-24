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
    Q_PROPERTY(bool pinned READ pinned NOTIFY changed)
    Q_PROPERTY(bool forwarded READ forwarded NOTIFY changed)
    Q_PROPERTY(bool played READ played NOTIFY changed)
    Q_PROPERTY(bool folded READ folded NOTIFY changed)
    Q_PROPERTY(int emojiOnly READ emojiOnly NOTIFY changed)
    Q_PROPERTY(int authorColor READ authorColor NOTIFY changed)
    Q_PROPERTY(int quoteColor READ quoteColor NOTIFY changed)
    Q_PROPERTY(int mediaWidth READ mediaWidth NOTIFY changed)
    Q_PROPERTY(int mediaHeight READ mediaHeight NOTIFY changed)
    Q_PROPERTY(int duration READ duration NOTIFY changed)
    Q_PROPERTY(int reactionCount READ reactionCount NOTIFY changed)
    Q_PROPERTY(int percent READ percent NOTIFY changed)
    Q_PROPERTY(qint64 fileSize READ fileSize NOTIFY changed)
    Q_PROPERTY(QString messageId READ messageId NOTIFY changed)
    Q_PROPERTY(QString sender READ sender NOTIFY changed)
    Q_PROPERTY(QString author READ author NOTIFY changed)
    Q_PROPERTY(QString text READ text NOTIFY changed)
    Q_PROPERTY(QString time READ time NOTIFY changed)
    Q_PROPERTY(QString quoteId READ quoteId NOTIFY changed)
    Q_PROPERTY(QString quoteChat READ quoteChat NOTIFY changed)
    Q_PROPERTY(QString quoteAuthor READ quoteAuthor NOTIFY changed)
    Q_PROPERTY(QString quoteText READ quoteText NOTIFY changed)
    Q_PROPERTY(QString quoteSymbol READ quoteSymbol NOTIFY changed)
    Q_PROPERTY(QString quoteThumbnail READ quoteThumbnail NOTIFY changed)
    Q_PROPERTY(QString reactions READ reactions NOTIFY changed)
    Q_PROPERTY(QString myReaction READ myReaction NOTIFY changed)
    Q_PROPERTY(QString thumbnail READ thumbnail NOTIFY changed)
    Q_PROPERTY(QString media READ media NOTIFY changed)
    Q_PROPERTY(QString mediaState READ mediaState NOTIFY changed)
    Q_PROPERTY(QString mediaError READ mediaError NOTIFY changed)
    Q_PROPERTY(QByteArray waveform READ waveform NOTIFY changed)
    Q_PROPERTY(QStringList can READ can NOTIFY changed)
    Q_PROPERTY(QVariantMap extra READ extra NOTIFY changed)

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
    bool pinned() const { return message().pinned; }
    bool forwarded() const { return message().forwarded; }
    bool played() const { return message().played; }
    bool folded() const { return message().folded; }
    int emojiOnly() const { return message().emojiOnly; }
    int authorColor() const { return message().authorColor; }
    int quoteColor() const { return message().quoteColor; }
    int mediaWidth() const { return message().mediaWidth; }
    int mediaHeight() const { return message().mediaHeight; }
    int duration() const { return message().duration; }
    int reactionCount() const { return message().reactionCount; }
    int percent() const { return message().percent; }
    qint64 fileSize() const { return message().fileSize; }
    QString messageId() const { return message().id; }
    QString sender() const { return message().sender; }
    QString author() const { return message().author; }
    QString text() const { return message().text; }
    QString time() const { return message().time; }
    QString quoteId() const { return message().quoteId; }
    QString quoteChat() const { return message().quoteChat; }
    QString quoteAuthor() const { return message().quoteAuthor; }
    QString quoteText() const { return message().quoteText; }
    QString quoteSymbol() const { return message().quoteSymbol; }
    QString quoteThumbnail() const { return message().quoteThumbnail; }
    QString reactions() const { return message().reactions; }
    QString myReaction() const { return message().myReaction; }
    QString thumbnail() const { return message().thumbnail; }
    QString media() const { return message().media; }
    QString mediaState() const { return message().mediaState; }
    QString mediaError() const { return message().mediaError; }
    QByteArray waveform() const { return message().waveform; }
    QStringList can() const { return message().can; }
    QVariantMap extra() const { return message().extra; }

Q_SIGNALS:
    void changed();

private:
    QPointer<TimelineSource> m_source;
    int m_row = -1;
};
