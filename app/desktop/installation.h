#pragma once

#include <QObject>
#include <QStringList>
#include <functional>
#include <qqmlregistration.h>

// WhatsLight as a single file that no package manager looks after, an AppImage: where it lies, how it gets into the menus
// of the desktop, and how a newer one takes its place. In a package all of this rests.
class Installation : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    // It runs from a single file
    Q_PROPERTY(bool portable READ portable CONSTANT)
    // That one is in its place and in the menus
    Q_PROPERTY(bool settled READ settled NOTIFY changed)
    // The place and the file that runs, as people write them
    Q_PROPERTY(QString folder READ folder CONSTANT)
    Q_PROPERTY(QString file READ file NOTIFY changed)
    // An older version is installed, and this one runs from somewhere else. "installed" is empty if that one does not start.
    Q_PROPERTY(bool outdated READ outdated NOTIFY changed)
    Q_PROPERTY(QString installed READ installed NOTIFY changed)
    Q_PROPERTY(QString problem READ problem NOTIFY changed)

public:
    explicit Installation(QObject *parent = nullptr);

    // The first thing in main(): finds out which file this is. Programs that are started from here do not get to know it.
    static void begin();
    // Whoever opens the downloaded file again gets the installed one instead, unless that is older. Then this does not return.
    static void handOver(const QStringList &arguments);
    // What has to be started to get this program again
    static QString program();
    static bool portable();
    // A path as the command of a menu entry
    static QString quoted(const QString &path);
    // Another program that WhatsLight needs, such as ffmpeg: the one in the file, or the one of the system
    static QString tool(const QString &name);
    // Whatever ends the session also ends the process that holds the file open, which would tear the program away from
    // itself while it still says goodbye. After this, that process stays until the program has ended.
    static void outlast();
    // Whether KDE shows that something starts when the key for the window or a button of a notification is pressed. Only
    // while nothing runs: otherwise the window is there at once, goes or stays closed, and the icon beside the pointer
    // would bounce in vain.
    static void announceStart(bool on);

    bool settled() const;
    QString folder() const;
    QString file() const;
    bool outdated() const;
    QString installed() const;
    QString problem() const { return m_problem; }

    // Copies the file to its place and puts WhatsLight into the menus. The file it was started from stays if wanted.
    Q_INVOKABLE bool settle(bool keep);
    // Takes both away again. Chats and settings stay.
    Q_INVOKABLE void leave();
    // The first start asks once whether to install, later the settings offer it
    Q_INVOKABLE bool shouldAsk();
    // After an update: what is in the menus may have changed as well
    void refresh();

    // Puts another file in the place of this one, after making sure that it runs and is this version. Returns what went wrong.
    static QString replace(const QString &file, const QString &version);

Q_SIGNALS:
    void changed();

private:
    static bool write(QString *problem);

    QString m_problem;
};
