#pragma once

#include <QObject>
#include <qqmlregistration.h>

// Address of the picture of a person or group. The core is asked for it when somebody comes into view, and the
// address changes when they choose another one.
class PersonPicture : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString person READ person WRITE setPerson NOTIFY changed)
    Q_PROPERTY(QString url READ url NOTIFY changed)

public:
    explicit PersonPicture(QObject *parent = nullptr);

    QString person() const { return m_person; }
    void setPerson(const QString &person);
    QString url() const { return m_url; }

Q_SIGNALS:
    void changed();

private:
    void refresh();

    QString m_person;
    QString m_url;
};
