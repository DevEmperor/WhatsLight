#include "words.h"

#include "whatslight_core.h"

#include <QCoreApplication>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocale>

using namespace Qt::StringLiterals;

namespace {
QString current = u"en"_s;
QVariantList all;

QByteArray key(const char *text, const char *comment)
{
    QByteArray key(text);
    key.append('\x1f');
    return key.append(comment);
}
} // namespace

Words::Words(QObject *parent)
    : QTranslator(parent)
{
}

QString Words::chosen(const QString &settings)
{
    QFile file(settings);
    return file.open(QIODevice::ReadOnly) ? QJsonDocument::fromJson(file.readAll())[u"language"].toString() : QString();
}

void Words::choose(const QString &wanted)
{
    size_t length = 0;
    uint8_t *bytes = whatslight_language(wanted.toUtf8().constData(), QLocale::system().uiLanguages().join(u',').toUtf8().constData(), &length);
    const QJsonDocument found = QJsonDocument::fromJson(QByteArray::fromRawData(reinterpret_cast<char *>(bytes), qsizetype(length)));
    whatslight_free(bytes, length);
    current = found[u"language"].toString();
    all.clear();
    for (const QJsonValue &language : found[u"languages"].toArray())
        all.append(QVariantMap{{u"code"_s, language[0].toString()}, {u"name"_s, language[1].toString()}});

    auto *words = new Words(QCoreApplication::instance());
    for (const QJsonValue &text : found[u"texts"].toArray())
        words->m_said.insert(key(text[0].toString().toUtf8().constData(), text[1].toString().toUtf8().constData()), text[2].toVariant().toStringList());
    QCoreApplication::installTranslator(words);
    // Dates and numbers of what Qt writes itself
    QLocale::setDefault(QLocale(current == "en"_L1 ? u"en_GB"_s : QString(current).replace(u'-', u'_')));
}

QString Words::language()
{
    return current;
}

QVariantList Words::languages()
{
    return all;
}

QString Words::translate(const char *, const char *text, const char *comment, int number) const
{
    if (number < 0) {
        const auto said = m_said.constFind(key(text, comment));
        if (said != m_said.constEnd())
            return said->first();
        return comment && *comment ? m_said.value(key(text, nullptr)).value(0) : QString();
    }
    const QStringList forms = m_said.value(key(text, nullptr));
    if (forms.isEmpty())
        return number == 1 && comment ? QString::fromUtf8(comment) : QString();
    return forms.value(int(whatslight_plural(current.toUtf8().constData(), uint64_t(number))), forms.last());
}
