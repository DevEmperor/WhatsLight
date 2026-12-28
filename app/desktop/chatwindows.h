#pragma once

#include <QHash>
#include <QObject>
#include <QSize>
#include <QVariantMap>

class Core;
class Desktop;
class PictureProvider;
class QQmlApplicationEngine;
class QQuickWindow;

// The windows with a single chat. The core says when one opens and closes, see core/src/panes.rs. Each has a QML engine
// and a Core of its own, so everything the parts of a window share there (Ui, Core, Theme) is about this window only.
class ChatWindows : public QObject
{
    Q_OBJECT

public:
    // Their size is remembered in a file, if wanted. The theme is only for tests
    ChatWindows(Core *core, Desktop *desktop, bool remember, const QString &theme);
    ~ChatWindows() override;

private:
    struct One
    {
        QQmlApplicationEngine *engine;
        Core *core;
        PictureProvider *pictures;
        QQuickWindow *window;
        QString account;
        QString chat;
    };

    void happened(const QString &name, const QVariantMap &data);
    void open(int pane, const QVariantMap &data);
    void close(int pane);
    // Before it goes, for the next one
    void note(const QQuickWindow *window);

    Core *m_core;
    Desktop *m_desktop;
    bool m_remember;
    QString m_theme;
    QHash<int, One> m_windows;
    QSize m_size;
};
