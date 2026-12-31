#include "excerpt.h"

#include <QDateTime>

using namespace Qt::StringLiterals;

QStringList Excerpt::folded() const
{
    QStringList ids;
    for (const Message &row : m_rows) {
        if (row.folded)
            ids += row.id;
    }
    return ids;
}

void Excerpt::take(TimelineSource *from, const QStringList &ids, const QLocale &locale, const QString &format)
{
    m_rows.clear();
    const Message *day = nullptr;
    for (int row = 0; from && row < from->count(); ++row) {
        const Message &message = from->at(row);
        if (message.kind == MessageKind::Day)
            day = &message;
        if (message.id.isEmpty() || !ids.contains(message.id))
            continue;
        if (day) {
            Message date = *day;
            if (const qint64 at = date.extra.value(u"at"_s).toLongLong())
                date.text = locale.toString(QDateTime::fromSecsSinceEpoch(at).date(), format);
            date.can.clear();
            m_rows.append(date);
            day = nullptr;
        }

        Message copy = message;
        copy.starred = false;
        copy.can.clear();
        for (const QString &own : {u"marks"_s, u"reminder"_s, u"held"_s})
            copy.extra.remove(own);
        // Only we know that a deleted message is still here, unless it is shown
        if (!copy.extra.value(u"deleted"_s).toMap().value(u"shown"_s).toBool())
            copy.extra.remove(u"deleted"_s);
        copy.extra.insert(u"still"_s, true);
        // Others may have been between them
        const bool goesOn = !m_rows.isEmpty() && m_rows.constLast().kind != MessageKind::Day
            && m_rows.constLast().outgoing == copy.outgoing && m_rows.constLast().sender == copy.sender;
        if (goesOn)
            m_rows.last().lastInGroup = false;
        copy.firstInGroup = !goesOn;
        copy.lastInGroup = true;
        copy.showAuthor = copy.firstInGroup && !copy.author.isEmpty();
        m_rows.append(copy);
    }
    Q_EMIT reset();
    Q_EMIT countChanged();
}
