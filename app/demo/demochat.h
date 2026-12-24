#pragma once

#include "timeline/timelinesource.h"

// A made-up group chat for development, always the same for the same length. It never touches a real account.
class DemoChat : public TimelineSource
{
    Q_OBJECT
    QML_ANONYMOUS

public:
    // The folder has the photos of writeDemoPhotos()
    explicit DemoChat(int messages, const QString &folder, QObject *parent = nullptr);

    int count() const override { return int(m_rows.size()); }
    const Message &at(int row) const override { return m_rows[row]; }
    QString dayLabel(int row) const override;

    // The events a chat has while it is open
    Q_INVOKABLE void receive(const QString &text);
    Q_INVOKABLE void react(int row, const QString &emoji);
    Q_INVOKABLE void addOlder(int messages);

private:
    QList<Message> generate(int messages, quint32 seed, qint64 lastSecond, bool withUnread) const;

    QString m_folder;
    QList<Message> m_rows;
    qint64 m_firstSecond = 0;
};
