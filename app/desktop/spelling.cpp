#include "spelling.h"

#include "updater.h"
#include "words.h"

#include <QCollator>
#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QJSEngine>
#include <QLocale>
#include <QNetworkReply>
#include <QRegularExpression>
#include <QSaveFile>
#include <QStandardPaths>
#include <QStringConverter>
#include <QThreadPool>
#include <algorithm>
#include <hunspell.hxx>
#include <unicode/uloc.h>

using namespace Qt::StringLiterals;

namespace {
Spelling *theSpelling = nullptr;

QString languageOf(const QString &code)
{
    return code.section(u'_', 0, 0);
}

// "ca_ES_VALENCIA" is more than Qt reads
QLocale localeOf(const QString &code)
{
    static const QRegularExpression variant(u"_[A-Z]{3,}$"_s);
    return QLocale(QString(code).remove(variant));
}

// Hunspell has names of its own for some encodings
QByteArray encodingName(const std::string &name)
{
    const QByteArray given = QByteArray::fromStdString(name).toUpper();
    return given.startsWith("MICROSOFT-CP") ? "windows-" + given.mid(12) : given;
}
} // namespace

struct Spelling::Dictionary {
    explicit Dictionary(const QString &file, const QString &code)
        : words(QFile::encodeName(file + u".aff"_s).constData(), QFile::encodeName(file + u".dic"_s).constData())
    {
        // Its name in itself is written the way its words are
        const QString name = localeOf(code).nativeLanguageName();
        if (!name.isEmpty())
            script = name[0].script();
        const QByteArray encoding = encodingName(words.get_dict_encoding());
        to = QStringEncoder(encoding.constData());
        from = QStringDecoder(encoding.constData());
        // Words the user taught other programs
        const QString taught = QDir::home().filePath(u".hunspell_"_s + code);
        if (QFileInfo(taught).isReadable())
            words.add_dic(QFile::encodeName(taught).constData());
    }

    std::optional<std::string> bytes(QString word)
    {
        const QByteArray bytes = to.encode(word.replace(u'’', u'\''));
        const bool fits = !to.hasError();
        to.resetState();
        return fits ? std::optional(bytes.toStdString()) : std::nullopt;
    }

    bool knows(const QString &word)
    {
        const auto text = bytes(word);
        return text && words.spell(*text);
    }

    QStringList suggestions(const QString &word)
    {
        QStringList all;
        if (const auto text = bytes(word)) {
            for (const std::string &one : words.suggest(*text))
                all.append(from.decode(QByteArrayView(one.data(), qsizetype(one.size()))));
        }
        return all;
    }

    Hunspell words;
    QStringEncoder to;
    QStringDecoder from;
    QChar::Script script = QChar::Script_Latin;
};

Spelling::Spelling(const QString &folder, bool madeUp, QObject *parent)
    : QObject(parent)
    , m_folder(folder)
{
    theSpelling = this;
    // Folders of the system, in the order in which they count
    m_places = QStandardPaths::locateAll(QStandardPaths::GenericDataLocation, u"hunspell"_s, QStandardPaths::LocateDirectory);
    m_places << u"/usr/share/hunspell"_s << u"/usr/share/myspell"_s << u"/usr/share/myspell/dicts"_s;
    m_places << qEnvironmentVariable("DICPATH").split(u':', Qt::SkipEmptyParts);
    QString list = u":/desktop/dictionaries.tsv"_s;
    const QString tests = madeUp ? qEnvironmentVariable("WHATSLIGHT_TEST_DICTIONARIES") : QString();
    if (!tests.isEmpty()) {
        m_places = {tests + u"/system"_s};
        list = tests + u"/dictionaries.tsv"_s;
    }
    if (QFile file(list); file.open(QIODevice::ReadOnly)) {
        const QStringList lines = QString::fromUtf8(file.readAll()).split(u'\n', Qt::SkipEmptyParts);
        m_source = tests.isEmpty() ? u"https://raw.githubusercontent.com/LibreOffice/dictionaries/%1/"_s.arg(lines.value(0)) : u"file://%1/"_s.arg(tests);
        for (const QString &line : lines.mid(1)) {
            const QStringList parts = line.split(u'\t');
            if (parts.size() == 6)
                m_offers[parts[0]] = {parts[1], {parts[2].toLongLong(), parts[4].toLongLong()}, {parts[3].toLatin1(), parts[5].toLatin1()}};
        }
    }
    if (QFile file(m_folder + u"/words.txt"_s); file.open(QIODevice::ReadOnly)) {
        const QStringList words = QString::fromUtf8(file.readAll()).split(u'\n', Qt::SkipEmptyParts);
        m_words = {words.begin(), words.end()};
    }
    look();
    refresh();
}

Spelling::~Spelling()
{
    theSpelling = nullptr;
}

Spelling *Spelling::create(QQmlEngine *, QJSEngine *)
{
    QJSEngine::setObjectOwnership(theSpelling, QJSEngine::CppOwnership);
    return theSpelling;
}

Spelling *Spelling::instance()
{
    return theSpelling;
}

QString Spelling::ownFile(const QString &code, bool words) const
{
    return m_folder + u'/' + code + (words ? u".dic"_s : u".aff"_s);
}

void Spelling::look()
{
    static const QRegularExpression code(u"^[a-z]{2,3}(_[A-Z][a-z]{3})?(_[A-Z]{2})?(_VALENCIA)?$"_s);
    m_here.clear();
    for (const QString &place : QStringList{m_folder} + m_places) {
        const QDir folder(place);
        // Many systems have the German of Germany under the name of Belgium as well: names by file, each with its base
        QMap<QString, QMap<QString, QString>> found;
        for (const QFileInfo &file : folder.entryInfoList({u"*.dic"_s}, QDir::Files | QDir::Readable, QDir::Name)) {
            const QString name = file.completeBaseName().replace(u'-', u'_');
            const QString base = place + u'/' + file.completeBaseName();
            if (code.match(name).hasMatch() && QFileInfo(base + u".aff"_s).isReadable())
                found[file.canonicalFilePath()][name] = base;
        }
        for (const auto &[target, names] : found.asKeyValueRange()) {
            const QString own = QFileInfo(target).completeBaseName().replace(u'-', u'_');
            const QString usual = QLocale(languageOf(names.firstKey())).name();
            const QString name = names.contains(own) ? own : names.contains(usual) ? usual : names.firstKey();
            if (!m_here.contains(name))
                m_here[name] = names[name];
        }
    }
}

QStringList Spelling::nearby() const
{
    // Somebody with an English desktop and German dates writes both
    QStringList locales;
    for (const QString &tag : QLocale::system().uiLanguages())
        locales << QString(tag).replace(u'-', u'_');
    for (const char *name : {"LC_ALL", "LANG", "LC_CTYPE", "LC_TIME", "LC_NUMERIC", "LC_MONETARY"})
        locales << qEnvironmentVariable(name).section(u'.', 0, 0).section(u'@', 0, 0);
    locales << QString(Words::language()).replace(u'-', u'_');
    // Those that are here come first
    const QStringList all = m_here.keys() + m_offers.keys();
    QStringList codes;
    for (const QString &locale : std::as_const(locales)) {
        const QString language = languageOf(locale) == "no"_L1 ? u"nb"_s : languageOf(locale);
        QStringList same = all;
        same.removeIf([&](const QString &code) { return languageOf(code) != language; });
        if (same.isEmpty())
            continue;
        QString best = locale;
        if (!all.contains(best)) {
            // Only the language is known, or there is nothing for this country
            if (std::ranges::any_of(codes, [&](const QString &code) { return languageOf(code) == language; }))
                continue;
            best = QLocale(language).name();
            if (!m_here.contains(best) && (m_here.contains(same.first()) || !all.contains(best)))
                best = same.first();
        }
        if (!codes.contains(best))
            codes << best;
    }
    return codes;
}

void Spelling::setOn(bool on)
{
    if (on == m_on)
        return;
    m_on = on;
    refresh();
}

void Spelling::setWanted(const QStringList &wanted)
{
    if (wanted == m_wanted)
        return;
    m_wanted = wanted;
    refresh();
}

void Spelling::setProxy(const QString &proxy)
{
    if (proxy == m_proxy)
        return;
    m_proxy = proxy;
    m_network.setProxy(Updater::way(proxy));
    Q_EMIT changed();
}

void Spelling::refresh()
{
    m_known.clear();
    m_used = m_wanted.isEmpty() ? nearby() : m_wanted;
    m_used.removeIf([this](const QString &code) { return !m_here.contains(code); });
    // Those nobody needs any more give their memory back
    for (const QString &code : m_loaded.keys()) {
        if (!m_on || !m_used.contains(code))
            m_loaded.remove(code);
    }
    Q_EMIT changed();
}

QString Spelling::nameOf(const QString &code) const
{
    const auto same = [&](const QString &other) { return other != code && languageOf(other) == languageOf(code); };
    const bool alone = std::none_of(m_here.keyBegin(), m_here.keyEnd(), same) && std::none_of(m_offers.keyBegin(), m_offers.keyEnd(), same);
    const QByteArray tag = (alone ? languageOf(code) : code).toLatin1(), inside = QLocale().name().toLatin1();
    char16_t name[160];
    UErrorCode error = U_ZERO_ERROR;
    const int length = uloc_getDisplayName(tag.constData(), inside.constData(), name, 160, &error);
    if (U_FAILURE(error) || length <= 0 || length > 160)
        return code;
    // Many languages write it small in a sentence
    QString text = QString::fromUtf16(name, length);
    return QLocale().toUpper(text.left(1)) + text.mid(1);
}

QVariantList Spelling::languages() const
{
    const QStringList near = nearby();
    QVariantList all;
    QStringList codes = m_here.keys() + m_offers.keys();
    codes.removeDuplicates();
    for (const QString &code : std::as_const(codes)) {
        const auto offer = m_offers.constFind(code);
        const qint64 size = offer == m_offers.constEnd() ? 0 : offer->sizes[0] + offer->sizes[1];
        all.append(QVariantMap{
            {u"code"_s, code}, {u"name"_s, nameOf(code)}, {u"here"_s, m_here.contains(code)},
            {u"own"_s, m_here.value(code) == m_folder + u'/' + code}, {u"near"_s, near.contains(code)},
            {u"size"_s, QLocale().formattedDataSize(size, 1, QLocale::DataSizeSIFormat)},
        });
    }
    QCollator order{QLocale()};
    std::ranges::sort(all, [&](const QVariant &a, const QVariant &b) {
        return order.compare(a.toMap()[u"name"_s].toString(), b.toMap()[u"name"_s].toString()) < 0;
    });
    return all;
}

QVariantMap Spelling::downloads() const
{
    QVariantMap all;
    for (const auto &[code, download] : m_downloads.asKeyValueRange())
        all[code] = download.progress;
    return all;
}

void Spelling::wake()
{
    for (const QString &code : std::as_const(m_used)) {
        if (m_loaded.contains(code) || m_loading.contains(code))
            continue;
        m_loading.insert(code);
        m_threads.start([this, code, file = m_here.value(code)] {
            auto dictionary = std::make_shared<Dictionary>(file, code);
            QMetaObject::invokeMethod(this, [this, code, dictionary] {
                m_loading.remove(code);
                // One that can't be read says nothing
                m_loaded[code] = dictionary->to.isValid() ? dictionary : nullptr;
                if (m_loading.isEmpty())
                    refresh();
            }, Qt::QueuedConnection);
        });
    }
}

std::vector<Spelling::Dictionary *> Spelling::judges(const QString &word) const
{
    // A German dictionary knows nothing about Greek
    std::vector<Dictionary *> all;
    for (const QString &code : m_used) {
        if (const auto one = m_loaded.value(code); one && one->script == word[0].script())
            all.push_back(one.get());
    }
    return all;
}

bool Spelling::isWrong(const QString &word)
{
    if (!m_on || word.size() < 2 || std::ranges::any_of(word, [](QChar letter) { return letter.isDigit(); }))
        return false;
    if (const auto known = m_known.constFind(word); known != m_known.constEnd())
        return *known;
    wake();
    if (!m_loading.isEmpty())
        return false;
    const auto all = judges(word);
    const bool wrong = !all.empty() && !learned(word) && std::ranges::none_of(all, [&](Dictionary *one) { return one->knows(word); });
    if (m_known.size() > 5000)
        m_known.clear();
    m_known.insert(word, wrong);
    return wrong;
}

QStringList Spelling::suggestions(const QString &word, const QStringList &around, int most)
{
    auto all = judges(word);
    const auto known = [&](Dictionary *one) { return std::ranges::count_if(around, [&](const QString &other) { return one->knows(other); }); };
    std::ranges::stable_sort(all, std::ranges::greater(), known);
    std::vector<QStringList> each;
    for (Dictionary *one : all)
        each.push_back(one->suggestions(word));
    QStringList best;
    if (all.size() > 1 && known(all[0]) > known(all[1]))
        best = each[0].mid(0, most);
    for (qsizetype at = 0; best.size() < most; ++at) {
        bool more = false;
        for (const QStringList &some : each) {
            if (at >= some.size())
                continue;
            more = true;
            if (best.size() < most && !best.contains(some[at]))
                best.append(some[at]);
        }
        if (!more)
            break;
    }
    return best;
}

bool Spelling::learned(const QString &word) const
{
    // At the beginning of a sentence it is written large
    return m_words.contains(word) || m_words.contains(word.toLower());
}

void Spelling::learn(const QString &word)
{
    m_words.insert(word);
    keepWords();
}

void Spelling::forget(const QString &word)
{
    m_words.remove(word);
    m_words.remove(word.toLower());
    keepWords();
}

void Spelling::keepWords()
{
    QStringList words(m_words.begin(), m_words.end());
    words.sort();
    QDir().mkpath(m_folder);
    if (QSaveFile file(m_folder + u"/words.txt"_s); file.open(QIODevice::WriteOnly)) {
        file.write(words.join(u'\n').toUtf8() + '\n');
        file.commit();
    }
    m_known.clear();
    Q_EMIT changed();
}

void Spelling::download(const QString &code)
{
    if (!m_offers.contains(code) || m_downloads.contains(code))
        return;
    m_downloads.insert(code, {});
    next(code);
    Q_EMIT progressed();
}

void Spelling::next(const QString &code)
{
    const Offer offer = m_offers.value(code);
    Download &download = m_downloads[code];
    const qint64 before = download.part ? offer.sizes[0] : 0, whole = offer.sizes[0] + offer.sizes[1], most = offer.sizes[download.part];
    QNetworkRequest request{QUrl(m_source + offer.path + (download.part ? u".dic"_s : u".aff"_s))};
    request.setHeader(QNetworkRequest::UserAgentHeader, u"WhatsLight"_s);
    request.setTransferTimeout(30'000);
    download.reply = m_network.get(request);
    connect(download.reply, &QNetworkReply::downloadProgress, this, [this, code, before, whole, most, reply = download.reply.get()](qint64 there) {
        if (there > most)
            return reply->abort();
        // Often enough for the eye
        if (const double progress = double(before + there) / double(whole); progress - m_downloads[code].progress > 0.02) {
            m_downloads[code].progress = progress;
            Q_EMIT progressed();
        }
    });
    connect(download.reply, &QNetworkReply::finished, this, [this, code] { arrived(code); });
}

void Spelling::arrived(const QString &code)
{
    Download &download = m_downloads[code];
    QNetworkReply *reply = download.reply;
    reply->deleteLater();
    const Offer offer = m_offers.value(code);
    const QByteArray data = reply->readAll();
    // The checksum of git, which is what the list of files at GitHub has
    QCryptographicHash sum(QCryptographicHash::Sha1);
    sum.addData("blob " + QByteArray::number(data.size()));
    sum.addData(QByteArrayView("\0", 1));
    sum.addData(data);
    const bool right = data.size() == offer.sizes[download.part] && sum.result().toHex() == offer.sums[download.part];
    if (reply->error() != QNetworkReply::NoError || !right) {
        const QString why = reply->error() == QNetworkReply::NoError ? tr("The file is not the one it should be") : reply->errorString();
        end(code);
        Q_EMIT failed(code, tr("The dictionary could not be downloaded: %1").arg(why));
        return;
    }
    download.parts[download.part] = data;
    if (++download.part < 2)
        return next(code);

    QDir().mkpath(m_folder);
    bool saved = true;
    for (const int part : {0, 1}) {
        QSaveFile file(ownFile(code, part));
        saved = saved && file.open(QIODevice::WriteOnly) && file.write(download.parts[part]) == download.parts[part].size() && file.commit();
    }
    // An older one from the system may have been in use
    m_loaded.remove(code);
    look();
    end(code);
    Q_EMIT listed();
    refresh();
    if (saved)
        Q_EMIT downloaded(code);
    else
        Q_EMIT failed(code, tr("The dictionary could not be saved in %1").arg(m_folder));
}

void Spelling::end(const QString &code)
{
    m_downloads.remove(code);
    Q_EMIT progressed();
}

void Spelling::cancel(const QString &code)
{
    const auto download = m_downloads.constFind(code);
    if (download == m_downloads.constEnd())
        return;
    if (QNetworkReply *reply = download->reply) {
        reply->disconnect(this);
        reply->abort();
        reply->deleteLater();
    }
    end(code);
}

void Spelling::remove(const QString &code)
{
    if (m_here.value(code) != m_folder + u'/' + code)
        return;
    QFile::remove(ownFile(code, true));
    QFile::remove(ownFile(code, false));
    m_loaded.remove(code);
    look();
    Q_EMIT listed();
    refresh();
}
