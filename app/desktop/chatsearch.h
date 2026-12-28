#pragma once

#include <QDBusMessage>
#include <QHash>
#include <QObject>
#include <QVariantMap>
#include <qqmlregistration.h>

// Lets the start menu and the search of KDE find chats by their names. Which ones fit decides the core.
class ChatSearch : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(bool on READ on WRITE setOn NOTIFY changed)

public:
    explicit ChatSearch(QObject *parent = nullptr);
    ~ChatSearch() override;

    bool on() const { return m_on; }
    void setOn(bool on);

    // chats: [{account, chat, title, text, picture, score, unread}], the best first
    Q_INVOKABLE void answer(int question, const QVariantList &chats);

    // From the desktop
    void ask(const QString &query, const QDBusMessage &message);
    void open(const QString &match, const QString &action);

    // KDE only looks for new searches when its list of them changes, or with the next login. So this says that this one is
    // wanted, unless somebody has already chosen, or takes that back.
    static void list(bool on);

Q_SIGNALS:
    void changed();
    void asked(const QString &query, int question);
    void opened(const QString &account, const QString &chat, bool peek);

private:
    void give(int question, const QVariantList &chats);

    bool m_on = false;
    int m_last = 0;
    QHash<int, QDBusMessage> m_waiting;
};
