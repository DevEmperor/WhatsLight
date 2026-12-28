#pragma once

#include "livetimeline.h"
#include "rowmodel.h"

#include <QHash>
#include <QImage>
#include <QJsonArray>
#include <QQmlPropertyMap>
#include <QVariantMap>

struct WhatsLightCore;
class QQmlEngine;

// The window's end of the Rust core. Requests go out as JSON; values, lists and events come back and are applied on
// the main thread in the order they were sent. A window with a single chat has a Core of its own, which talks to Rust
// through that of the window with the list.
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
    // The number of the window, 0 for the one with the list of chats
    Q_PROPERTY(int pane READ pane CONSTANT)

public:
    // No default for the parent: QML would prefer a second object of its own over create()
    explicit Core(QObject *parent);
    // For a window with a single chat and its engine
    Core(Core *main, int pane, QQmlEngine *engine);
    ~Core() override;
    // The one of the window with the list of chats
    static Core *instance();
    // The one of the window something in QML belongs to
    static Core *of(const QObject *object);
    static Core *create(QQmlEngine *engine, QJSEngine *);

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
    int pane() const { return m_pane; }

    // {do: "open_chat", chat: id}, see core/src/requests.rs
    Q_INVOKABLE void send(const QVariantMap &request);
    // Without anything that belongs to a script
    static QVariant plain(const QVariant &value);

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
    void prepare();
    void apply(const QJsonArray &changes);
    const Picture &ask(QHash<QString, Picture> &pictures, const QString &id, const QString &request);

    WhatsLightCore *m_core = nullptr;
    Core *m_main = nullptr;
    int m_pane = 0;
    QQmlEngine *m_engine = nullptr;
    // Of the windows with a single chat, by their number
    QHash<int, Core *> m_panes;
    QQmlPropertyMap *m_state;
    LiveTimeline *m_timeline;
    QHash<QString, RowModel *> m_lists;
    QHash<QString, Picture> m_pictures;
    QHash<QString, Picture> m_largePictures;
    QHash<QString, QImage> m_callPictures;
    bool m_demo = false;
};
