#include "livetimeline.h"

#include <QHash>
#include <QJsonArray>

#include <algorithm>

using namespace Qt::StringLiterals;

namespace {
MessageKind::Value kindOf(const QString &name)
{
    static const QHash<QString, MessageKind::Value> kinds{
        {u"day"_s, MessageKind::Day},
        {u"unread"_s, MessageKind::Unread},
        {u"notice"_s, MessageKind::Notice},
        {u"encryption"_s, MessageKind::Encryption},
        {u"typing"_s, MessageKind::Typing},
        {u"text"_s, MessageKind::Text},
        {u"image"_s, MessageKind::Image},
        {u"video"_s, MessageKind::Video},
        {u"gif"_s, MessageKind::Gif},
        {u"note"_s, MessageKind::VideoNote},
        {u"album"_s, MessageKind::Album},
        {u"voice"_s, MessageKind::Voice},
        {u"audio"_s, MessageKind::Audio},
        {u"document"_s, MessageKind::Document},
        {u"sticker"_s, MessageKind::Sticker},
        {u"pack"_s, MessageKind::StickerPack},
        {u"location"_s, MessageKind::Location},
        {u"contact"_s, MessageKind::Contact},
        {u"poll"_s, MessageKind::Poll},
        {u"business"_s, MessageKind::Business},
        {u"deleted"_s, MessageKind::Deleted},
        {u"phone"_s, MessageKind::Phone},
        {u"call"_s, MessageKind::Call},
        {u"event"_s, MessageKind::Event},
        {u"invite"_s, MessageKind::Invite},
        {u"offer"_s, MessageKind::Offer},
    };
    return kinds.value(name, MessageKind::Unknown);
}

MessageStatus::Value statusOf(const QString &name)
{
    static const QHash<QString, MessageStatus::Value> all{
        {u"pending"_s, MessageStatus::Pending}, {u"sent"_s, MessageStatus::Sent},
        {u"delivered"_s, MessageStatus::Delivered}, {u"read"_s, MessageStatus::Read},
        {u"failed"_s, MessageStatus::Failed},
    };
    return all.value(name, MessageStatus::None);
}

Message read(const QJsonObject &row)
{
    Message message;
    message.kind = kindOf(row[u"kind"].toString());
    message.status = statusOf(row[u"status"].toString());
    message.id = row[u"id"].toString();
    message.day = row[u"day"].toString();
    message.outgoing = row[u"out"].toBool();
    message.firstInGroup = row[u"first"].toBool();
    message.lastInGroup = row[u"last"].toBool();
    message.edited = row[u"edited"].toBool();
    message.starred = row[u"starred"].toBool();
    message.pinned = row[u"pinned"].toBool();
    message.forwarded = row[u"forwarded"].toBool();
    message.played = row[u"played"].toBool();
    message.folded = row[u"folded"].toBool();
    message.sender = row[u"sender"].toString();
    message.author = row[u"author"].toString();
    // The others know it as well, for the bar above the text field when they are answered
    message.showAuthor = message.firstInGroup && !message.author.isEmpty();
    message.authorColor = quint8(row[u"colour"].toInt());
    message.emojiOnly = quint8(row[u"emoji"].toInt());
    message.text = row[u"text"].toString();
    message.time = row[u"time"].toString();
    for (const QJsonValue &value : row[u"spans"].toArray()) {
        const QJsonArray span = value.toArray();
        message.spans.append({span[0].toInt(), span[1].toInt(), quint8(span[2].toInt()), span[3].toString()});
    }
    if (const QJsonObject quote = row[u"quote"].toObject(); !quote.isEmpty()) {
        message.quoteId = quote[u"id"].toString();
        message.quoteChat = quote[u"chat"].toString();
        message.quoteAuthor = quote[u"author"].toString();
        message.quoteColor = quint8(quote[u"colour"].toInt());
        message.quoteText = quote[u"text"].toString();
        message.quoteSymbol = quote[u"symbol"].toString();
        message.quoteThumbnail = quote[u"thumbnail"].toString();
    }
    message.reactions = row[u"reactions"].toString();
    message.reactionCount = row[u"reaction_count"].toInt();
    message.myReaction = row[u"my_reaction"].toString();
    message.mediaWidth = quint16(qBound(0, row[u"width"].toInt(), 65535));
    message.mediaHeight = quint16(qBound(0, row[u"height"].toInt(), 65535));
    message.duration = row[u"seconds"].toInt();
    for (const QJsonValue &bar : row[u"waveform"].toArray())
        message.waveform.append(char(bar.toInt()));
    message.thumbnail = row[u"thumbnail"].toString();
    if (const QJsonObject file = row[u"file"].toObject(); !file.isEmpty()) {
        message.media = file[u"path"].toString();
        message.mediaState = file[u"state"].toString();
        message.mediaError = file[u"error"].toString();
        message.percent = file[u"percent"].toInt(-1);
        message.fileSize = file[u"size"].toInteger();
    }
    for (const QJsonValue &action : row[u"can"].toArray())
        message.can.append(action.toString());
    message.extra = row[u"extra"].toObject().toVariantMap();
    return message;
}
} // namespace

QString LiveTimeline::dayLabel(int row) const
{
    // Notices at the very beginning have no day of their own
    for (; row < m_rows.size(); ++row) {
        if (!m_rows[row].day.isEmpty())
            return m_rows[row].day;
    }
    return {};
}

int LiveTimeline::rowOf(const QString &message) const
{
    for (qsizetype row = m_rows.size() - 1; row >= 0; --row) {
        if (m_rows[row].id == message)
            return int(row);
        if (m_rows[row].kind != MessageKind::Album)
            continue;
        const QVariantList items = m_rows[row].extra.value(u"items"_s).toList();
        for (const QVariant &item : items) {
            if (item.toMap().value(u"id"_s) == message)
                return int(row);
        }
    }
    return -1;
}

QStringList LiveTimeline::tagsOf(const QString &message) const
{
    QStringList ids;
    if (const int row = rowOf(message); row >= 0) {
        const QVariantList marks = m_rows[row].extra.value(u"marks"_s).toList();
        for (const QVariant &mark : marks)
            ids += mark.toMap().value(u"id"_s).toString();
    }
    return ids;
}

int LiveTimeline::unreadRow() const
{
    return rowOf(u"unread"_s);
}

double LiveTimeline::dayAt(int row) const
{
    for (qsizetype at = qMin<qsizetype>(row, m_rows.size() - 1); at >= 0; --at) {
        if (m_rows[at].kind == MessageKind::Day)
            return m_rows[at].extra.value(u"at"_s).toDouble();
    }
    return 0;
}

QString LiveTimeline::lastEditable() const
{
    for (qsizetype row = m_rows.size() - 1; row >= 0; --row) {
        if (m_rows[row].outgoing)
            return m_rows[row].can.contains("edit"_L1) ? m_rows[row].id : QString();
    }
    return {};
}

bool LiveTimeline::waits() const
{
    return std::any_of(m_rows.cbegin(), m_rows.cend(), [](const Message &row) {
        return row.extra.value(u"held"_s).toMap().value(u"ends"_s).toDouble() > 0;
    });
}

void LiveTimeline::apply(const QJsonObject &change)
{
    if (const QJsonValue rows = change[u"reset"]; rows.isArray()) {
        m_rows.clear();
        for (const QJsonValue &row : rows.toArray())
            m_rows.append(read(row.toObject()));
        m_chat = change[u"of"].toString();
        Q_EMIT reset();
        Q_EMIT countChanged();
    }
    const auto insert = [this](int at, QList<Message> rows) {
        const int count = int(rows.size());
        m_rows.insert(at, count, {});
        std::ranges::move(rows, m_rows.begin() + at);
        Q_EMIT rowsInserted(at, count);
    };
    const auto remove = [this](int at, int count) {
        m_rows.remove(at, count);
        Q_EMIT rowsRemoved(at, count);
    };
    const qsizetype before = m_rows.size();
    for (const QJsonValue &value : change[u"steps"].toArray()) {
        const QJsonObject step = value.toObject();
        if (const int at = step[u"remove"].toInt(-1); at >= 0) {
            remove(at, step[u"count"].toInt());
        } else if (const int at = step[u"insert"].toInt(-1); at >= 0) {
            QList<Message> rows;
            for (const QJsonValue &row : step[u"rows"].toArray())
                rows.append(read(row.toObject()));
            insert(at, std::move(rows));
        } else if (const int from = step[u"move"].toInt(-1); from >= 0) {
            QList<Message> row{m_rows[from]};
            remove(from, 1);
            insert(step[u"to"].toInt(), std::move(row));
        } else if (const int at = step[u"change"].toInt(-1); at >= 0) {
            m_rows[at] = read(step[u"row"].toObject());
            Q_EMIT rowChanged(at);
        }
    }
    if (before != m_rows.size())
        Q_EMIT countChanged();
}
