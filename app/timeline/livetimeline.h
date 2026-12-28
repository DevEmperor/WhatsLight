#pragma once

#include "timelinesource.h"

#include <QJsonObject>

// The messages of the open chat, as the core sends them
class LiveTimeline : public TimelineSource
{
    Q_OBJECT
    QML_ELEMENT
    QML_UNCREATABLE("Provided by Core")
    Q_PROPERTY(QString chat READ chat NOTIFY reset)

public:
    using TimelineSource::TimelineSource;

    int count() const override { return int(m_rows.size()); }
    const Message &at(int row) const override { return m_rows[row]; }
    QString dayLabel(int row) const override;
    QString chat() const { return m_chat; }

    // Row of a message, also of a picture inside an album, or -1
    Q_INVOKABLE int rowOf(const QString &message) const;
    Q_INVOKABLE int unreadRow() const;
    // A moment of the day a row belongs to, in seconds, or 0
    Q_INVOKABLE double dayAt(int row) const;
    // The ids of its tags
    Q_INVOKABLE QStringList tagsOf(const QString &message) const;
    // The newest own message that can still be edited
    Q_INVOKABLE QString lastEditable() const;
    // Whether an own message can still be taken back before it is sent
    Q_INVOKABLE bool waits() const;

    void apply(const QJsonObject &change);

private:
    QList<Message> m_rows;
    QString m_chat;
};
