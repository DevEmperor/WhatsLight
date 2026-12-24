#include "demochat.h"

#include <QDateTime>
#include <QRandomGenerator>
#include <QStringList>
#include <algorithm>
#include <cmath>

using namespace Qt::StringLiterals;

namespace {
struct Person {
    const char *name;
    int color;
};

constexpr Person people[] = {{"Nora Lindqvist", 0}, {"Tomás Rivera", 1}, {"Aiko Tanaka", 2},
                             {"Ben Okafor", 3},     {"Clara Weiss", 4},  {"Mateusz Zieliński", 5}};

const QStringList &sentences()
{
    static const QStringList list{
        u"Good morning everyone"_s,
        u"I just checked the forecast and it looks dry until Sunday evening"_s,
        u"Sounds good to me"_s,
        u"ok"_s,
        u"Can somebody bring the big thermos? Mine is still at my sister's place"_s,
        u"On my way"_s,
        u"The trail starts right behind the station, you can't miss it"_s,
        u"I'll be about ten minutes late, the bus is stuck in traffic"_s,
        u"No worries, we'll wait at the café"_s,
        u"Did you see the pictures from last time? The one with the goat is my new favourite"_s,
        u"Haha yes, it looked straight into the camera"_s,
        u"Who is driving?"_s,
        u"I can take three people, but the boot is already full with the tent and the cooking gear"_s,
        u"That was a wonderful day, thank you all"_s,
        u"See you at eight then"_s,
        u"Perfect"_s,
        u"I found a shortcut that saves us almost an hour. It is a bit steep in the middle, but there is a rope to "
        "hold on to and the view from up there is worth every step"_s,
        u"Don't forget sunscreen"_s,
        u"Has anyone seen my blue scarf? I think I left it in the hut"_s,
        u"It's on the hook next to the door"_s,
        u"Let's split the costs later"_s,
        u"I paid for the tickets, 14.50 each"_s,
        u"Wait, is that the early train or the one after?"_s,
        u"The early one"_s,
        u"My knee is much better, I walked twelve kilometres yesterday without any trouble"_s,
        u"We should do this more often"_s,
        u"Does the hut take cards or only cash?"_s,
        u"Only cash, and they close the kitchen at half past seven"_s,
        u"I'm bringing cake"_s,
        u"Now I have to come"_s,
    };
    return list;
}

const QStringList &emojiMessages()
{
    static const QStringList list{u"👍"_s, u"😂"_s, u"❤️"_s, u"🥾⛰️"_s, u"🎉🎉🎉"_s, u"😍"_s};
    return list;
}

const QStringList &emojis()
{
    static const QStringList list{u"😂"_s, u"👍"_s, u"🙏"_s, u"☀️"_s, u"😅"_s, u"🥾"_s, u"🎂"_s};
    return list;
}

QString day(qint64 second)
{
    const QDate date = QDateTime::fromSecsSinceEpoch(second).date();
    const qint64 ago = date.daysTo(QDate::currentDate());
    const QLocale english(QLocale::English, QLocale::UnitedStates);
    if (ago == 0)
        return u"Today"_s;
    if (ago == 1)
        return u"Yesterday"_s;
    if (ago < 7)
        return english.dayName(date.dayOfWeek());
    return english.toString(date, u"M/d/yyyy"_s);
}

QString clock(qint64 second)
{
    return QDateTime::fromSecsSinceEpoch(second).toString(u"HH:mm"_s);
}

Message chip(MessageKind::Value kind, const QString &text)
{
    Message message;
    message.kind = kind;
    message.text = text;
    message.firstInGroup = message.lastInGroup = true;
    return message;
}

// Fills one message, returns how many pictures were used
void fill(Message &message, QRandomGenerator &random, int number)
{
    const auto pick = [&random](const QStringList &list) { return list[random.bounded(list.size())]; };
    const int dice = random.bounded(1000);
    if (dice < 60) {
        message.kind = MessageKind::Image;
        static constexpr std::pair<int, int> sizes[] = {{1600, 1200}, {1200, 1600}, {1920, 1080}, {1080, 1920}, {1200, 1200}};
        std::tie(message.mediaWidth, message.mediaHeight) = sizes[random.bounded(5)];
        message.media = u"photo-%1.jpg"_s.arg(number % 24);
        if (random.bounded(3) == 0)
            message.text = pick(sentences());
        return;
    }
    if (dice < 100) {
        message.kind = MessageKind::Voice;
        message.duration = 3 + random.bounded(110);
        message.played = random.bounded(3) != 0;
        message.waveform.resize(64);
        double level = 40;
        for (char &sample : message.waveform) {
            level = qBound(8.0, level + random.bounded(50) - 25, 100.0);
            sample = char(level);
        }
        return;
    }
    if (dice < 150) {
        message.text = pick(emojiMessages());
        message.emojiOnly = message.text.startsWith(u"🎉"_s) ? 3 : message.text.startsWith(u"🥾"_s) ? 2 : 1;
        return;
    }
    message.text = pick(sentences());
    // Now and then somebody writes a lot
    if (dice > 900) {
        for (int i = random.bounded(5); i >= 0; --i)
            message.text += (i % 3 == 2 ? u"\n\n"_s : u". "_s) + pick(sentences());
    }
    if (dice < 300)
        message.text += u' ' + pick(emojis());
    else if (dice < 325) {
        message.text += u' ';
        const QString link = u"https://example.org/trail/%1"_s.arg(number);
        message.spans.append({int(message.text.size()), int(link.size()), TextSpan::Link});
        message.text += link;
    } else if (dice < 350) {
        const int end = int(message.text.indexOf(u' '));
        message.spans.append({0, end < 0 ? int(message.text.size()) : end, TextSpan::Bold});
    } else if (dice < 365) {
        const QString mention = u"@Ben Okafor "_s;
        message.text.prepend(mention);
        message.spans.append({0, int(mention.size()) - 1, TextSpan::Mention});
    }
}
} // namespace

DemoChat::DemoChat(int messages, const QString &folder, QObject *parent)
    : TimelineSource(parent)
    , m_folder(folder)
{
    const qint64 last = QDateTime::currentSecsSinceEpoch() - 90;
    m_rows = generate(messages, 1, last, true);
    m_firstSecond = last - qint64(messages) * 900;
}

QList<Message> DemoChat::generate(int messages, quint32 seed, qint64 lastSecond, bool withUnread) const
{
    QRandomGenerator random(seed);
    QList<Message> rows;
    rows.reserve(messages + messages / 60);
    // A chip keeps the larger distance to the message before it
    const auto appendChip = [&rows](MessageKind::Value kind, const QString &text) {
        if (!rows.isEmpty())
            rows.last().lastInGroup = true;
        rows.append(chip(kind, text));
    };
    qint64 second = lastSecond - qint64(messages) * 900;
    QDate date;
    int author = -1; // -1 is the user
    for (int number = 0; number < messages; ++number) {
        second += 900;
        const QDate today = QDateTime::fromSecsSinceEpoch(second).date();
        const bool newDay = today != date;
        if (newDay) {
            date = today;
            appendChip(MessageKind::Day, day(second));
        }
        const bool unread = withUnread && number == messages - 4;
        if (unread)
            appendChip(MessageKind::Unread, u"4 unread messages"_s);
        if (random.bounded(400) == 0) {
            appendChip(MessageKind::Notice, u"%1 changed the group description"_s.arg(
                                                QString::fromUtf8(people[random.bounded(6)].name)));
        }

        const int before = author;
        if (random.bounded(100) < 55)
            author = random.bounded(100) < 35 ? -1 : random.bounded(6);
        if (withUnread && number >= messages - 4)
            author = number % 2 ? 2 : 4;
        Message message;
        fill(message, random, number);
        if (!message.media.isEmpty())
            message.media.prepend(m_folder + u'/');
        message.time = clock(second);
        message.outgoing = author < 0;
        const bool afterChip = rows.isEmpty() || rows.last().kind < MessageKind::Text;
        message.firstInGroup = afterChip || author != before;
        if (message.firstInGroup && !rows.isEmpty())
            rows.last().lastInGroup = true;
        if (author < 0) {
            message.status = messages - number < 6 ? MessageStatus::Delivered : MessageStatus::Read;
        } else {
            message.author = QString::fromUtf8(people[author].name);
            message.authorColor = quint8(people[author].color);
            message.showAuthor = message.firstInGroup;
        }
        if (random.bounded(100) < 7 && number > 10) {
            const int quoted = random.bounded(6);
            message.quoteAuthor = QString::fromUtf8(people[quoted].name);
            message.quoteColor = quint8(people[quoted].color);
            message.quoteText = sentences()[random.bounded(sentences().size())];
        }
        if (random.bounded(100) < 6) {
            message.reactions = emojis()[random.bounded(emojis().size())];
            message.reactionCount = 1 + random.bounded(3);
            if (message.reactionCount > 1)
                message.reactions += u"❤️"_s;
        }
        message.edited = message.kind == MessageKind::Text && random.bounded(100) < 3;
        message.starred = random.bounded(100) < 2;
        message.forwarded = random.bounded(100) < 2;
        rows.append(message);
    }
    if (!rows.isEmpty())
        rows.last().lastInGroup = true;
    return rows;
}

QString DemoChat::dayLabel(int row) const
{
    for (int i = qMin(row, count() - 1); i >= 0; --i) {
        if (m_rows[i].kind == MessageKind::Day)
            return m_rows[i].text;
    }
    return {};
}

void DemoChat::receive(const QString &text)
{
    Message message;
    message.text = text;
    message.author = QString::fromUtf8(people[2].name);
    message.authorColor = quint8(people[2].color);
    message.time = clock(QDateTime::currentSecsSinceEpoch());
    message.lastInGroup = true;
    message.firstInGroup = message.showAuthor = m_rows.isEmpty() || m_rows.last().author != message.author;
    const int row = count();
    if (!message.firstInGroup) {
        m_rows.last().lastInGroup = false;
        Q_EMIT rowChanged(row - 1);
    }
    m_rows.append(message);
    Q_EMIT rowsInserted(row, 1);
    Q_EMIT countChanged();
}

void DemoChat::react(int row, const QString &emoji)
{
    if (row < 0 || row >= count())
        return;
    m_rows[row].reactions = emoji;
    m_rows[row].reactionCount = emoji.isEmpty() ? 0 : 1;
    Q_EMIT rowChanged(row);
}

void DemoChat::addOlder(int messages)
{
    const QList<Message> older = generate(messages, quint32(count()), m_firstSecond - 900, false);
    m_firstSecond -= qint64(messages) * 900;
    m_rows = older + m_rows;
    Q_EMIT rowsInserted(0, int(older.size()));
    Q_EMIT countChanged();
}
