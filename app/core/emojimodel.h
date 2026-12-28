#pragma once

#include <QAbstractListModel>
#include <QStringList>
#include <qqmlregistration.h>

// Rows of the emoji picker: a heading, or as many emoji as fit into the width. Whole rows keep the list fast, single
// cells would be almost 2,000 items.
class EmojiModel : public QAbstractListModel
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int columns MEMBER m_columns NOTIFY changed)
    Q_PROPERTY(QString search MEMBER m_search NOTIFY changed)
    Q_PROPERTY(QStringList recent MEMBER m_recent NOTIFY changed)
    // 0 is yellow, 1 to 5 are the skin tones
    Q_PROPERTY(int tone MEMBER m_tone NOTIFY changed)
    Q_PROPERTY(QStringList groups READ groups NOTIFY rebuilt)

public:
    explicit EmojiModel(QObject *parent = nullptr);

    int rowCount(const QModelIndex &parent = {}) const override { return parent.isValid() ? 0 : int(m_rows.size()); }
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override;

    QStringList groups() const { return m_groups; }
    Q_INVOKABLE int rowOfGroup(int group) const { return m_starts.value(group, 0); }
    Q_INVOKABLE int groupOfRow(int row) const;
    Q_INVOKABLE QStringList tones(const QString &emoji) const;
    // What fits a word, for the search and for ":smile" in the text field. The recent ones come first, then the best.
    Q_INVOKABLE QStringList matching(const QString &word) const;

Q_SIGNALS:
    void changed();
    void rebuilt();

private:
    struct Row {
        QString heading;
        QStringList emoji;
    };
    void rebuild();
    QString toned(const QString &emoji) const;

    int m_columns = 8;
    int m_tone = 0;
    QString m_search;
    QStringList m_recent;
    QList<Row> m_rows;
    QStringList m_groups;
    QList<int> m_starts;
};
