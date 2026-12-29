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
    QStringList names;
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
                QStringList names;
                for (const QJsonValue &name : item[3].toArray())
                    names.append(name.toString());
                next.emoji.append({item[0].toString(), u' ' + item[1].toString() + u' ', tones, names});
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

QStringList EmojiModel::matching(const QString &word) const
{
    const QString key = word.toLower();
    if (key.isEmpty())
        return {};
    // Its name, a word of its name, one of its other words, the beginning of a word, somewhere in a word
    enum Fit { Name, InName, Word, Beginning, Inside, None };
    const auto fit = [&key, space = QChar(u' ')](const Emoji &emoji) {
        if (emoji.names.contains(key))
            return Name;
        if (emoji.words.contains(space + key + space)) {
            const auto named = [&](const QString &name) { return (space + name + space).contains(space + key + space); };
            return std::ranges::any_of(emoji.names, named) ? InName : Word;
        }
        if (emoji.words.contains(space + key))
            return Beginning;
        return key.size() > 2 && emoji.words.contains(key) ? Inside : None;
    };
    // Some have a sign at the end that only says how to draw them
    const auto bare = [](QString emoji) { return emoji.remove(QChar(0xfe0f)); };
    QHash<QString, qsizetype> used;
    for (qsizetype at = 0; at < m_recent.size(); ++at) {
        const QStringList known = tones(m_recent[at]);
        const QString plain = bare(known.isEmpty() ? m_recent[at] : known.first());
        if (!used.contains(plain))
            used.insert(plain, at);
    }

    struct Found {
        int place;
        QString text;
    };
    QList<Found> found;
    for (const Group &group : all()) {
        for (const Emoji &emoji : group.emoji) {
            const Fit how = fit(emoji);
            if (how == None)
                continue;
            // Recent ones lead those that fit as well: all whole words, and then all beginnings of words
            const qsizetype recent = how == Inside ? -1 : used.value(bare(emoji.text), -1);
            const int step = 1000;
            const int start = how <= Word ? 0 : (Beginning + 1) * step;
            found.append(recent < 0 ? Found{start + (1 + how) * step, toned(emoji.text)} : Found{start + int(recent), m_recent[recent]});
        }
    }
    std::ranges::stable_sort(found, {}, &Found::place);
    QStringList result;
    result.reserve(found.size());
    for (const Found &one : std::as_const(found))
        result.append(one.text);
    return result;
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
        add(tr("Recent"), m_recent);
        for (const Group &group : all()) {
            QStringList emoji;
            for (const Emoji &next : group.emoji)
                emoji.append(toned(next.text));
            add(group.name, emoji);
        }
    } else {
        add(tr("Search results"), matching(words));
    }
    endResetModel();
    Q_EMIT rebuilt();
}
