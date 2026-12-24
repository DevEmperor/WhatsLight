#pragma once

#include <QByteArray>
#include <QList>
#include <QString>
#include <qqmlregistration.h>

// One row of a chat. Besides messages, day chips, the unread divider and notices are rows too.
namespace MessageKind {
Q_NAMESPACE
QML_ELEMENT
enum Value : quint8 { Day, Unread, Notice, Text, Image, Voice };
Q_ENUM_NS(Value)
} // namespace MessageKind

namespace MessageStatus {
Q_NAMESPACE
QML_ELEMENT
enum Value : quint8 { None, Pending, Sent, Delivered, Read };
Q_ENUM_NS(Value)
} // namespace MessageStatus

struct TextSpan {
    enum Style : quint8 { Bold = 1, Italic = 2, Strike = 4, Code = 8, Link = 16, Mention = 32 };
    int start = 0;
    int length = 0;
    quint8 styles = 0;

    bool operator==(const TextSpan &) const = default;
};

struct Message {
    MessageKind::Value kind = MessageKind::Text;
    MessageStatus::Value status = MessageStatus::None;
    bool outgoing = false;
    bool firstInGroup = false; // carries the tail
    bool lastInGroup = false;  // followed by a larger gap
    bool showAuthor = false;
    bool edited = false;
    bool starred = false;
    bool forwarded = false;
    bool played = false;
    quint8 emojiOnly = 0; // number of emoji if the text has nothing else, at most 3
    quint8 authorColor = 0;
    quint8 quoteColor = 0;
    quint16 mediaWidth = 0;
    quint16 mediaHeight = 0;
    int duration = 0; // seconds
    int reactionCount = 0;
    QString author;
    QString avatar;
    QString text;
    QString time;
    QString quoteAuthor;
    QString quoteText;
    QString reactions;
    QString media;
    QList<TextSpan> spans;
    QByteArray waveform; // one byte per bar, 0 to 100
};
