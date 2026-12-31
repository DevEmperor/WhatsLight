#pragma once

#include "timelinesource.h"

#include <QLocale>

// Some messages of a chat, for a picture that others see. What they do not see themselves is left out, such as stars,
// tags and reminders, and nothing can be done with the messages in it.
class Excerpt : public TimelineSource
{
    Q_OBJECT
    QML_ELEMENT
    // Long messages of which only the beginning is here
    Q_PROPERTY(QStringList folded READ folded NOTIFY reset)

public:
    using TimelineSource::TimelineSource;

    int count() const override { return int(m_rows.size()); }
    const Message &at(int row) const override { return m_rows[row]; }
    QString dayLabel(int) const override { return {}; }
    QStringList folded() const;

    // Takes over the messages with these ids, each day with its date. "Today" would be wrong tomorrow
    Q_INVOKABLE void take(TimelineSource *from, const QStringList &ids, const QLocale &locale, const QString &format);

private:
    QList<Message> m_rows;
};
