#pragma once

#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QObject>
#include <QPointer>
#include <QVariantList>
#include <qqmlregistration.h>

// Finds places by name with OpenStreetMap's Nominatim. Nothing is sent before find() is called, so only when somebody
// asked for it.
class PlaceSearch : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    // [{name, address, latitude, longitude}]
    Q_PROPERTY(QVariantList places READ places NOTIFY changed)
    // "", "searching", "done" or "failed"
    Q_PROPERTY(QString state READ state NOTIFY changed)

public:
    using QObject::QObject;

    QVariantList places() const { return m_places; }
    QString state() const { return m_state; }

    Q_INVOKABLE void find(const QString &text);

Q_SIGNALS:
    void changed();

private:
    void finish(const QString &state, const QVariantList &places);

    QNetworkAccessManager m_network;
    QPointer<QNetworkReply> m_reply;
    QVariantList m_places;
    QString m_state;
};
