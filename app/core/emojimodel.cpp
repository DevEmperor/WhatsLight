#include "emojimodel.h"

#include "whatslight_core.h"

#include <QFontDatabase>
#include <QHash>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QRawFont>
#include <algorithm>

using namespace Qt::StringLiterals;

namespace {
struct Emoji {
    QString text;
    QString words;
    QStringList tones;
};
struct Group {
    QString name;
    QList<Emoji> emoji;
};

// Whether the emoji font knows the first sign. The newest emoji come to a font later than to Unicode.
bool drawable(const QString &emoji)
{
    static const QRawFont font = [] {
        for (const QString &family : QFontDatabase::families()) {
            if (family.contains("emoji"_L1, Qt::CaseInsensitive))
                return QRawFont::fromFont(QFont(family));
        }
        return QRawFont();
    }();
    const QList<uint> points = emoji.toUcs4();
    return !font.isValid() || points.isEmpty() || font.supportsCharacter(points.first());
}

const QList<Group> &all()
{
    static const QList<Group> groups = [] {
        size_t length = 0;
        uint8_t *bytes = whatslight_emoji(&length);
        const QByteArray json = QByteArray::fromRawData(reinterpret_cast<char *>(bytes), qsizetype(length));
        const QJsonArray array = QJsonDocument::fromJson(json).array();
        whatslight_free(bytes, length);
        QList<Group> result;
        for (const QJsonValue &group : array) {
            Group next{group[u"name"].toString(), {}};
            for (const QJsonValue &item : group[u"items"].toArray()) {
                QStringList tones;
                if (!drawable(item[0].toString()))
                    continue;
                for (const QJsonValue &tone : item[2].toArray())
                    tones.append(tone.toString());
                next.emoji.append({item[0].toString(), u' ' + item[1].toString(), tones});
            }
            result.append(next);
        }
        return result;
    }();
    return groups;
}

const QHash<QString, QStringList> &allTones()
{
    static const QHash<QString, QStringList> tones = [] {
        QHash<QString, QStringList> result;
        for (const Group &group : all()) {
            for (const Emoji &emoji : group.emoji) {
                if (!emoji.tones.isEmpty())
                    result.insert(emoji.text, emoji.tones);
            }
        }
        return result;
    }();
    return tones;
}
} // namespace

EmojiModel::EmojiModel(QObject *parent)
    : QAbstractListModel(parent)
{
    connect(this, &EmojiModel::changed, this, &EmojiModel::rebuild);
    rebuild();
}

QVariant EmojiModel::data(const QModelIndex &index, int role) const
{
    if (!checkIndex(index, CheckIndexOption::IndexIsValid))
        return {};
    const Row &row = m_rows[index.row()];
    return role == Qt::UserRole ? QVariant(row.heading) : QVariant(row.emoji);
}

QHash<int, QByteArray> EmojiModel::roleNames() const
{
    return {{Qt::UserRole, "heading"}, {Qt::UserRole + 1, "emoji"}};
}

int EmojiModel::groupOfRow(int row) const
{
    const auto next = std::ranges::upper_bound(m_starts, row);
    return qMax(0, int(next - m_starts.begin()) - 1);
}

QStringList EmojiModel::tones(const QString &emoji) const
{
    for (auto it = allTones().begin(); it != allTones().end(); ++it) {
        if (it.key() == emoji || it->contains(emoji))
            return QStringList{it.key()} + *it;
    }
    return {};
}

QString EmojiModel::toned(const QString &emoji) const
{
    return m_tone > 0 ? allTones().value(emoji).value(m_tone - 1, emoji) : emoji;
}

QStringList EmojiModel::matching(const QString &word, int most) const
{
    // Words that start like this come before words that contain it
    QStringList first;
    QStringList then;
    const QString key = word.toLower();
    for (const Group &group : all()) {
        for (const Emoji &emoji : group.emoji) {
            if (emoji.words.contains(u' ' + key))
                first.append(toned(emoji.text));
            else if (key.size() > 2 && emoji.words.contains(key))
                then.append(toned(emoji.text));
        }
    }
    return (first + then).mid(0, most);
}

void EmojiModel::rebuild()
{
    beginResetModel();
    m_rows.clear();
    m_groups.clear();
    m_starts.clear();
    const auto add = [this](const QString &name, const QStringList &emoji) {
        if (emoji.isEmpty())
            return;
        m_groups.append(name);
        m_starts.append(int(m_rows.size()));
        m_rows.append({name, {}});
        for (qsizetype i = 0; i < emoji.size(); i += qMax(1, m_columns))
            m_rows.append({{}, emoji.mid(i, qMax(1, m_columns))});
    };
    const QString words = m_search.trimmed();
    if (words.isEmpty()) {
        add(u"Recent"_s, m_recent);
        for (const Group &group : all()) {
            QStringList emoji;
            for (const Emoji &next : group.emoji)
                emoji.append(toned(next.text));
            add(group.name, emoji);
        }
    } else {
        add(u"Search results"_s, matching(words, 300));
    }
    endResetModel();
    Q_EMIT rebuilt();
}
