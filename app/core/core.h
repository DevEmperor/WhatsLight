#pragma once

#include "livetimeline.h"
#include "rowmodel.h"

#include <QHash>
#include <QImage>
#include <QJsonArray>
#include <QQmlPropertyMap>
#include <QVariantMap>

struct WhatsLightCore;

// The window's end of the Rust core. Requests go out as JSON; values, lists and events come back and are applied on
// the main thread in the order they were sent.
class Core : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // Single values by name: link, me, settings, chat, info, call …
    Q_PROPERTY(QQmlPropertyMap *state READ state CONSTANT)
    Q_PROPERTY(LiveTimeline *timeline READ timeline CONSTANT)
    Q_PROPERTY(RowModel *chats READ chats CONSTANT)
    Q_PROPERTY(RowModel *contacts READ contacts CONSTANT)
    Q_PROPERTY(RowModel *found READ found CONSTANT)
    Q_PROPERTY(RowModel *starred READ starred CONSTANT)
    Q_PROPERTY(RowModel *chatStarred READ chatStarred CONSTANT)
    Q_PROPERTY(RowModel *calls READ calls CONSTANT)
    Q_PROPERTY(bool demo READ demo CONSTANT)

public:
    // No default for the parent: QML would prefer a second object of its own over create()
    explicit Core(QObject *parent);
    ~Core() override;
    static Core *instance();
    static Core *create(QQmlEngine *, QJSEngine *);

    void start(const QVariantMap &options);
    // Waits a few seconds at most for the last messages
    void stop();

    QQmlPropertyMap *state() const { return m_state; }
    LiveTimeline *timeline() const { return m_timeline; }
    RowModel *chats() const { return m_lists[QStringLiteral("chats")]; }
    RowModel *contacts() const { return m_lists[QStringLiteral("contacts")]; }
    RowModel *found() const { return m_lists[QStringLiteral("found")]; }
    RowModel *starred() const { return m_lists[QStringLiteral("starred")]; }
    // Of the chat the drawer shows
    RowModel *chatStarred() const { return m_lists[QStringLiteral("chat_starred")]; }
    RowModel *calls() const { return m_lists[QStringLiteral("calls")]; }
    bool demo() const { return m_demo; }

    // {do: "open_chat", chat: id}, see core/src/requests.rs
    Q_INVOKABLE void send(const QVariantMap &request);

    // Path and version of somebody's picture, asked for once
    struct Picture {
        QString path;
        int version = 0;
        bool asked = false;
    };
    const Picture &picture(const QString &id);
    // The same in its full size
    const Picture &largePicture(const QString &id);

    QImage callPicture(const QString &slot) const { return m_callPictures.value(slot); }

Q_SIGNALS:
    void happened(const QString &name, const QVariantMap &data);
    void pictureChanged(const QString &id);
    void callPictureChanged(const QString &slot);

private:
    void apply(const QJsonArray &changes);
    const Picture &ask(QHash<QString, Picture> &pictures, const QString &id, const QString &request);

    WhatsLightCore *m_core = nullptr;
    QQmlPropertyMap *m_state;
    LiveTimeline *m_timeline;
    QHash<QString, RowModel *> m_lists;
    QHash<QString, Picture> m_pictures;
    QHash<QString, Picture> m_largePictures;
    QHash<QString, QImage> m_callPictures;
    bool m_demo = false;
};
