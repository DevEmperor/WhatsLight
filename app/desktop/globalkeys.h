#pragma once

#include <QObject>
#include <functional>
#include <qqmlregistration.h>

// Keys that work in every window. The desktop stores and shows them in its settings, none is set from the start.
// They exist where the service of KDE runs.
class GlobalKeys : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool available READ available NOTIFY availableChanged)
    // Offers them to the desktop. Made-up chats leave it alone.
    Q_PROPERTY(bool wanted READ wanted WRITE setWanted NOTIFY wantedChanged)

public:
    explicit GlobalKeys(QObject *parent = nullptr);

    bool available() const;
    bool wanted() const { return m_wanted; }
    void setWanted(bool wanted);

    // Where the person chooses the keys
    Q_INVOKABLE void openSettings();

Q_SIGNALS:
    void availableChanged();
    void wantedChanged();
    // "show", "mute", "accept" or "end"
    void pressed(const QString &what);

private:
    void offer();
    void handOver(const QStringList &before, const QString &name, const QString &text);
    void ask(const QString &method, const QVariantList &arguments, const std::function<void(const QVariantList &)> &then);

    bool m_wanted = false;
    bool m_offered = false;
};
