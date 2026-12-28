#include "composerformat.h"

#include <QAbstractTextDocumentLayout>
#include <QFontMetricsF>
#include <QRegularExpression>
#include <QTextBlock>
#include <QTextBoundaryFinder>
#include <Sonnet/Speller>

using namespace Qt::StringLiterals;

ComposerFormat::ComposerFormat(QObject *parent)
    : QSyntaxHighlighter(parent)
    , m_speller(std::make_unique<Sonnet::Speller>())
{
    connect(this, &ComposerFormat::changed, this, &QSyntaxHighlighter::rehighlight);
}

ComposerFormat::~ComposerFormat() = default;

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

bool ComposerFormat::misspelled(const QString &word) const
{
    if (word.size() < 2 || !m_speller->isValid())
        return false;
    const auto digit = [](QChar c) { return c.isDigit(); };
    return std::ranges::none_of(word, digit) && m_speller->isMisspelled(word);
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
    QTextBoundaryFinder finder(QTextBoundaryFinder::Word, text);
    for (qsizetype from = 0, to = finder.toNextBoundary(); to >= 0; from = to, to = finder.toNextBoundary()) {
        const QString word = text.mid(from, to - from);
        if (!word.isEmpty() && word[0].isLetter() && misspelled(word)) {
            for (qsizetype i = from; i < to; ++i) {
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
    if (!document())
        return {};
    const QString text = document()->toPlainText();
    QTextBoundaryFinder finder(QTextBoundaryFinder::Word, text);
    finder.setPosition(position);
    const qsizetype from = finder.isAtBoundary() && position < text.size() ? position : finder.toPreviousBoundary();
    finder.setPosition(qMax<qsizetype>(from, 0));
    const qsizetype to = finder.toNextBoundary();
    if (from < 0 || to < 0)
        return {};
    const QString word = text.mid(from, to - from);
    if (word.isEmpty() || !word[0].isLetter() || !misspelled(word))
        return {};
    return {{u"word"_s, word}, {u"from"_s, from}, {u"to"_s, to}, {u"suggestions"_s, m_speller->suggest(word).mid(0, 5)}};
}

void ComposerFormat::addWord(const QString &word)
{
    m_speller->addToPersonal(word);
    rehighlight();
}
