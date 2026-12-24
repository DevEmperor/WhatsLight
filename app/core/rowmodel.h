#pragma once

#include <QAbstractListModel>
#include <QJsonArray>
#include <QJsonObject>
#include <QVariantMap>
#include <qqmlregistration.h>

// A list the core keeps up to date with single steps. Delegates get the whole row as one object.
class RowModel : public QAbstractListModel
{
    Q_OBJECT
    QML_ELEMENT
    QML_UNCREATABLE("Provided by Core")
    Q_PROPERTY(int count READ count NOTIFY countChanged)
    // What the list belongs to, for example the search words
    Q_PROPERTY(QString of READ of NOTIFY wasReset)

public:
    using QAbstractListModel::QAbstractListModel;

    int count() const { return int(m_rows.size()); }
    QString of() const { return m_of; }
    int rowCount(const QModelIndex &parent = {}) const override { return parent.isValid() ? 0 : count(); }
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override { return {{Qt::UserRole, "row"}}; }

    Q_INVOKABLE QVariantMap at(int row) const { return m_rows.value(row); }
    Q_INVOKABLE int find(const QString &id) const;

    void apply(const QJsonObject &change);

Q_SIGNALS:
    void countChanged();
    void wasReset();

private:
    QList<QVariantMap> m_rows;
    QString m_of;
};
