#pragma once

#include <QMenu>
#include <QPointer>
#include <QVariantMap>

class Desktop;

// The menu of the icon in the tray. The desktop paints it, so the drawings beside the entries come along as pictures in
// the colour of its text.
class TrayMenu : public QMenu
{
    Q_OBJECT

public:
    explicit TrayMenu(Desktop *desktop);

    // state as in Desktop::menu
    void refresh(const QVariantMap &state, bool quiet);

private:
    QAction *add(QMenu *menu, const QString &drawing, const QString &text);
    void draw(QAction *action) const;
    void showAccounts(const QVariantList &accounts);
    void showRecent(const QVariantList &chats);

    Desktop *m_desktop;
    QAction *m_mute;
    QAction *m_accept;
    QAction *m_end;
    QAction *m_afterCall;
    QAction *m_newChat;
    QMenu *m_recent;
    QAction *m_calls;
    QAction *m_status;
    QAction *m_markRead;
    QMenu *m_quiet;
    QAction *m_loud;
    QAction *m_lock;
    QVariantList m_accounts;
    QVariantList m_chats;
    QList<QPointer<QAction>> m_accountActions;
};
