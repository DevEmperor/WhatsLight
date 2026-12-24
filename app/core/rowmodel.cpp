#include "rowmodel.h"

using namespace Qt::StringLiterals;

QVariant RowModel::data(const QModelIndex &index, int role) const
{
    if (role != Qt::UserRole || !checkIndex(index, CheckIndexOption::IndexIsValid))
        return {};
    return m_rows[index.row()];
}

int RowModel::find(const QString &id) const
{
    for (int row = 0; row < m_rows.size(); ++row) {
        if (m_rows[row].value(u"id"_s) == id)
            return row;
    }
    return -1;
}

void RowModel::apply(const QJsonObject &change)
{
    const int before = count();
    if (const QJsonValue rows = change[u"reset"]; rows.isArray()) {
        beginResetModel();
        m_rows.clear();
        for (const QJsonValue &row : rows.toArray())
            m_rows.append(row.toObject().toVariantMap());
        m_of = change[u"of"].toString();
        endResetModel();
        Q_EMIT wasReset();
    }
    for (const QJsonValue &value : change[u"steps"].toArray()) {
        const QJsonObject step = value.toObject();
        if (const int at = step[u"remove"].toInt(-1); at >= 0) {
            const int amount = step[u"count"].toInt();
            beginRemoveRows({}, at, at + amount - 1);
            m_rows.remove(at, amount);
            endRemoveRows();
        } else if (const int at = step[u"insert"].toInt(-1); at >= 0) {
            const QJsonArray rows = step[u"rows"].toArray();
            beginInsertRows({}, at, at + int(rows.size()) - 1);
            for (int i = 0; i < rows.size(); ++i)
                m_rows.insert(at + i, rows[i].toObject().toVariantMap());
            endInsertRows();
        } else if (const int from = step[u"move"].toInt(-1); from >= 0) {
            const int to = step[u"to"].toInt();
            if (beginMoveRows({}, from, from, {}, to > from ? to + 1 : to)) {
                m_rows.move(from, to);
                endMoveRows();
            }
        } else if (const int at = step[u"change"].toInt(-1); at >= 0) {
            m_rows[at] = step[u"row"].toObject().toVariantMap();
            Q_EMIT dataChanged(index(at), index(at));
        }
    }
    if (before != count())
        Q_EMIT countChanged();
}
