#pragma once

#include <QObject>
#include <QPointer>
#include <qqmlregistration.h>

class Core;

// Address of the picture of a person or group. The core is asked for it when somebody comes into view, and the
// address changes when they choose another one.
class PersonPicture : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString person READ person WRITE setPerson NOTIFY changed)
    // In a large place the usual picture would show its pixels. It stands in until the large one is there.
    Q_PROPERTY(bool large READ large WRITE setLarge NOTIFY changed)
    // Of the corners, in pixels of the screen. -1 makes a circle.
    Q_PROPERTY(int radius READ radius WRITE setRadius NOTIFY changed)
    Q_PROPERTY(QString url READ url NOTIFY changed)

public:
    explicit PersonPicture(QObject *parent = nullptr);

    QString person() const { return m_person; }
    void setPerson(const QString &person);
    bool large() const { return m_large; }
    void setLarge(bool large);
    int radius() const { return m_radius; }
    void setRadius(int radius);
    QString url() const { return m_url; }

Q_SIGNALS:
    void changed();

private:
    void refresh();

    QPointer<Core> m_core;
    QString m_person;
    QString m_url;
    bool m_large = false;
    int m_radius = -1;
};
