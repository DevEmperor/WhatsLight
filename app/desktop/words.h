#pragma once

#include <QHash>
#include <QStringList>
#include <QTranslator>
#include <QVariantList>

// The language of the window. The core has the texts, see core/src/language.rs, qsTr() and tr() ask here for them.
//
// A text for a number has %n in it, and the text for exactly one beside it: qsTr("%n votes", "1 vote", votes).
class Words : public QTranslator
{
    Q_OBJECT

public:
    explicit Words(QObject *parent = nullptr);

    // Before the first text is shown. Empty takes the first one of the desktop that there is
    static void choose(const QString &wanted);
    // What the settings say, or "system"
    static QString chosen(const QString &settings);
    // Its code, such as "pt-BR"
    static QString language();
    // [{code, name}], each named in itself
    static QVariantList languages();

    QString translate(const char *context, const char *text, const char *comment, int number) const override;
    bool isEmpty() const override { return false; }

private:
    // By text and comment
    QHash<QByteArray, QStringList> m_said;
};
