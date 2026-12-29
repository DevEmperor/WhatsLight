#pragma once

#include <QColor>
#include <QQuickTextDocument>
#include <QSyntaxHighlighter>
#include <qqmlregistration.h>

// Shows formatting while it is typed: *bold*, _italic_, ~strikethrough~, `code` and mentions. Emoji are larger than the
// words, and unknown words get a wavy line, see spelling.h.
class ComposerFormat : public QSyntaxHighlighter
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QQuickTextDocument *textDocument READ textDocument WRITE setTextDocument NOTIFY changed)
    // Names after an @
    Q_PROPERTY(QStringList mentions MEMBER m_mentions WRITE setMentions NOTIFY changed)
    Q_PROPERTY(QColor linkColor MEMBER m_linkColor NOTIFY changed)
    Q_PROPERTY(QColor markColor MEMBER m_markColor NOTIFY changed)
    // In points
    Q_PROPERTY(double emojiSize MEMBER m_emojiSize NOTIFY changed)
    // How much further down the words of the first line are because of its emoji
    Q_PROPERTY(double drop READ drop NOTIFY dropChanged)

public:
    explicit ComposerFormat(QObject *parent = nullptr);

    QQuickTextDocument *textDocument() const { return m_document; }
    void setTextDocument(QQuickTextDocument *document);
    void setMentions(const QStringList &mentions);
    double drop() const { return m_drop; }

    // The word at this position if it is wrong, with "from", "to" and "suggestions". One the user taught has "learned"
    Q_INVOKABLE QVariantMap correctionsAt(int position) const;
    Q_INVOKABLE void addWord(const QString &word);
    Q_INVOKABLE void removeWord(const QString &word);

Q_SIGNALS:
    void changed();
    void dropChanged();

protected:
    void highlightBlock(const QString &text) override;

private:
    struct Word {
        qsizetype from;
        qsizetype to;
        QString text;
    };
    // Without those of addresses and names
    QList<Word> words(const QString &text) const;
    void measure();

    QQuickTextDocument *m_document = nullptr;
    double m_emojiSize = 0;
    double m_drop = 0;
    QStringList m_mentions;
    QColor m_linkColor = Qt::darkGreen;
    QColor m_markColor = Qt::gray;
};
