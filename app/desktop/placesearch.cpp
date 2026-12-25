#include "placesearch.h"

#include "desktop.h"

#include <QCoreApplication>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QNetworkReply>
#include <QUrlQuery>

using namespace Qt::StringLiterals;

void PlaceSearch::find(const QString &text)
{
    if (m_reply)
        m_reply->abort();
    if (!Desktop::outside()) {
        finish(u"done"_s, {QVariantMap{{u"name"_s, u"Harbour Café"_s}, {u"address"_s, u"Pier 3, Example Town"_s},
                                       {u"latitude"_s, 53.5461}, {u"longitude"_s, 9.9662}}});
        return;
    }
    QUrl url(u"https://nominatim.openstreetmap.org/search"_s);
    QUrlQuery query;
    query.addQueryItem(u"format"_s, u"jsonv2"_s);
    query.addQueryItem(u"limit"_s, u"10"_s);
    query.addQueryItem(u"q"_s, QString::fromLatin1(QUrl::toPercentEncoding(text)));
    url.setQuery(query);
    QNetworkRequest request(url);
    // Nominatim wants to know which program asks
    request.setHeader(QNetworkRequest::UserAgentHeader, u"WhatsLight/%1"_s.arg(QCoreApplication::applicationVersion()));
    request.setTransferTimeout(15'000);
    QNetworkReply *reply = m_network.get(request);
    m_reply = reply;
    connect(reply, &QNetworkReply::finished, this, [this, reply] {
        reply->deleteLater();
        if (reply->error() == QNetworkReply::OperationCanceledError && m_reply != reply)
            return;
        if (reply->error() != QNetworkReply::NoError)
            return finish(u"failed"_s, {});
        QVariantList places;
        const QJsonArray found = QJsonDocument::fromJson(reply->readAll()).array();
        for (const QJsonValue &entry : found) {
            const QString whole = entry[u"display_name"_s].toString();
            const QString name = entry[u"name"_s].toString();
            places.append(QVariantMap{
                {u"name"_s, name.isEmpty() ? whole.section(u", "_s, 0, 0) : name},
                {u"address"_s, name.isEmpty() ? whole.section(u", "_s, 1) : whole.mid(whole.startsWith(name + u", "_s) ? name.size() + 2 : 0)},
                {u"latitude"_s, entry[u"lat"_s].toString().toDouble()},
                {u"longitude"_s, entry[u"lon"_s].toString().toDouble()},
            });
        }
        finish(u"done"_s, places);
    });
    finish(u"searching"_s, {});
}

void PlaceSearch::finish(const QString &state, const QVariantList &places)
{
    m_state = state;
    m_places = places;
    Q_EMIT changed();
}
