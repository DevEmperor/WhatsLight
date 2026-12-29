#include "composerformat.h"

#include "spelling.h"

#include <QAbstractTextDocumentLayout>
#include <QFontMetricsF>
#include <QRegularExpression>
#include <QTextBlock>
#include <QTextBoundaryFinder>

using namespace Qt::StringLiterals;

ComposerFormat::ComposerFormat(QObject *parent)
    : QSyntaxHighlighter(parent)
{
    connect(this, &ComposerFormat::changed, this, &QSyntaxHighlighter::rehighlight);
    if (Spelling *spelling = Spelling::instance())
        connect(spelling, &Spelling::changed, this, &QSyntaxHighlighter::rehighlight);
}

void ComposerFormat::setTextDocument(QQuickTextDocument *document)
{
    if (m_document == document)
        return;
    if (QTextDocument *before = this->document())
        before->disconnect(this);
    m_document = document;
    setDocument(document ? document->textDocument() : nullptr);
    if (QTextDocument *text = this->document())
        connect(text, &QTextDocument::contentsChanged, this, &ComposerFormat::measure);
    Q_EMIT changed();
}

void ComposerFormat::measure()
{
    double drop = 0;
    if (const QTextBlock first = document()->firstBlock(); m_emojiSize > 0 && first.isValid()) {
        // Makes sure that its lines are there
        document()->documentLayout()->blockBoundingRect(first);
        if (const QTextLayout *layout = first.layout(); layout->lineCount() > 0)
            drop = qMax(0.0, layout->lineAt(0).ascent() - QFontMetricsF(document()->defaultFont()).ascent());
    }
    if (qAbs(drop - m_drop) < 0.01)
        return;
    m_drop = drop;
    Q_EMIT dropChanged();
}

void ComposerFormat::setMentions(const QStringList &mentions)
{
    if (m_mentions == mentions)
        return;
    m_mentions = mentions;
    Q_EMIT changed();
}

QList<ComposerFormat::Word> ComposerFormat::words(const QString &text) const
{
    static const QRegularExpression address(uR"(\S*(?:://|www\.|@)\S*|\S+\.[a-z]{2,}/\S*)"_s);
    QList<bool> skipped(text.size(), false);
    for (const QRegularExpressionMatch &match : address.globalMatch(text))
        std::fill(skipped.begin() + match.capturedStart(), skipped.begin() + match.capturedEnd(), true);
    for (const QString &name : m_mentions) {
        const QString token = u'@' + name;
        for (qsizetype at = text.indexOf(token); at >= 0; at = text.indexOf(token, at + token.size()))
            std::fill_n(skipped.begin() + at, token.size(), true);
    }
    QList<Word> all;
    QTextBoundaryFinder finder(QTextBoundaryFinder::Word, text);
    for (qsizetype from = 0, to = finder.toNextBoundary(); to >= 0; from = to, to = finder.toNextBoundary()) {
        if (to > from && text[from].isLetter() && !skipped[from])
            all.append({from, to, text.mid(from, to - from)});
    }
    return all;
}

void ComposerFormat::highlightBlock(const QString &text)
{
    // Style of every character, since *_both_* is possible
    QList<QTextCharFormat> formats(text.size());
    static const struct {
        QRegularExpression pattern;
        void (*apply)(QTextCharFormat &);
    } marks[] = {
        {QRegularExpression(uR"((?<![\p{L}\p{N}*])\*(?=\S)([^*]*[^*\s])\*(?![\p{L}\p{N}*]))"_s),
         [](QTextCharFormat &format) { format.setFontWeight(QFont::DemiBold); }},
        {QRegularExpression(uR"((?<![\p{L}\p{N}_])_(?=\S)([^_]*[^_\s])_(?![\p{L}\p{N}_]))"_s),
         [](QTextCharFormat &format) { format.setFontItalic(true); }},
        {QRegularExpression(uR"((?<![\p{L}\p{N}~])~(?=\S)([^~]*[^~\s])~(?![\p{L}\p{N}~]))"_s),
         [](QTextCharFormat &format) { format.setFontStrikeOut(true); }},
        {QRegularExpression(uR"((?<!`)`([^`]+)`(?!`))"_s),
         [](QTextCharFormat &format) { format.setFontFamilies({u"monospace"_s}); }},
    };
    QTextCharFormat mark;
    mark.setForeground(m_markColor);
    for (const auto &[pattern, apply] : marks) {
        for (const QRegularExpressionMatch &match : pattern.globalMatch(text)) {
            for (qsizetype i = match.capturedStart(1); i < match.capturedEnd(1); ++i)
                apply(formats[i]);
            formats[match.capturedStart()].merge(mark);
            formats[match.capturedEnd() - 1].merge(mark);
        }
    }
    for (const QString &name : std::as_const(m_mentions)) {
        const QString token = u'@' + name;
        for (qsizetype at = text.indexOf(token); at >= 0; at = text.indexOf(token, at + token.size())) {
            for (qsizetype i = at; i < at + token.size(); ++i)
                formats[i].setForeground(m_linkColor);
        }
    }
    if (Spelling *spelling = Spelling::instance()) {
        for (const Word &word : words(text)) {
            if (!spelling->isWrong(word.text))
                continue;
            for (qsizetype i = word.from; i < word.to; ++i) {
                formats[i].setUnderlineStyle(QTextCharFormat::SpellCheckUnderline);
                formats[i].setUnderlineColor(QColor(0xea, 0x00, 0x38));
            }
        }
    }
    // Whole ones only: a face with a skin tone, a flag or a family is made of several characters
    static const QRegularExpression emoji(
        uR"((?=\p{Emoji_Presentation}|\p{Extended_Pictographic}\x{FE0F}|\p{Regional_Indicator}|[0-9#*]\x{FE0F}\x{20E3})\X)"_s);
    if (m_emojiSize > 0) {
        for (const QRegularExpressionMatch &match : emoji.globalMatch(text)) {
            for (qsizetype i = match.capturedStart(); i < match.capturedEnd(); ++i)
                formats[i].setFontPointSize(m_emojiSize);
        }
    }
    for (qsizetype i = 0; i < text.size(); ++i) {
        if (!formats[i].isEmpty())
            setFormat(int(i), 1, formats[i]);
    }
}

QVariantMap ComposerFormat::correctionsAt(int position) const
{
    Spelling *spelling = Spelling::instance();
    const QTextBlock block = document() ? document()->findBlock(position) : QTextBlock();
    if (!spelling || !block.isValid())
        return {};
    const QList<Word> all = words(block.text());
    const qsizetype at = position - block.position();
    const auto word = std::ranges::find_if(all, [&](const Word &word) { return word.from <= at && at <= word.to; });
    if (word == all.end())
        return {};
    if (spelling->learned(word->text))
        return {{u"learned"_s, word->text}};
    if (!spelling->isWrong(word->text))
        return {};
    QStringList around;
    for (const Word &one : all)
        around.append(one.text);
    return {{u"word"_s, word->text}, {u"from"_s, word->from + block.position()}, {u"to"_s, word->to + block.position()},
            {u"suggestions"_s, spelling->suggestions(word->text, around, 5)}};
}

void ComposerFormat::addWord(const QString &word)
{
    Spelling::instance()->learn(word);
}

void ComposerFormat::removeWord(const QString &word)
{
    Spelling::instance()->forget(word);
}
