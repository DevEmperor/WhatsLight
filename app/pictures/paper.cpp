#include "paper.h"

#include "installation.h"

#include <QRegularExpression>

using namespace Qt::StringLiterals;

namespace {
// More pages than anybody scrolls through in a chat
constexpr int Most = 2000;
constexpr int Patience = 20000;
}

void Paper::setPath(const QString &path)
{
    if (m_path == path)
        return;
    m_path = path;
    m_sheets.clear();
    m_failed = false;
    if (m_reader) {
        m_reader->disconnect(this);
        m_reader->kill();
        m_reader.release()->deleteLater();
    }
    if (!path.isEmpty()) {
        m_reader = std::make_unique<QProcess>();
        m_reader->setStandardErrorFile(QProcess::nullDevice());
        const auto done = [this] {
            m_sheets = read(QString::fromUtf8(m_reader->readAllStandardOutput()));
            m_failed = m_sheets.isEmpty();
            Q_EMIT changed();
        };
        connect(m_reader.get(), &QProcess::finished, this, done);
        connect(m_reader.get(), &QProcess::errorOccurred, this, [done](QProcess::ProcessError error) {
            if (error == QProcess::FailedToStart)
                done();
        });
        m_reader->start(Installation::tool(u"pdfinfo"_s), {u"-f"_s, u"1"_s, u"-l"_s, QString::number(Most), path});
    }
    Q_EMIT changed();
}

QVariantList Paper::read(const QString &facts)
{
    static const QRegularExpression size(u"^Page +(\\d+) size: +([\\d.]+) x ([\\d.]+)"_s, QRegularExpression::MultilineOption);
    static const QRegularExpression turn(u"^Page +(\\d+) rot: +(\\d+)"_s, QRegularExpression::MultilineOption);
    QHash<int, int> turns;
    for (const QRegularExpressionMatch &match : turn.globalMatch(facts))
        turns.insert(match.captured(1).toInt(), match.captured(2).toInt());
    QVariantList sheets;
    for (const QRegularExpressionMatch &match : size.globalMatch(facts)) {
        QSizeF sheet(match.captured(2).toDouble(), match.captured(3).toDouble());
        if (turns.value(match.captured(1).toInt()) % 180)
            sheet.transpose();
        // A page without a size would divide by nothing
        if (sheet.width() < 1 || sheet.height() < 1)
            sheet = QSizeF(595, 842);
        sheets.append(sheet);
    }
    return sheets;
}

QImage Paper::draw(const QString &path, int sheet, int width)
{
    const QString number = QString::number(sheet);
    QProcess painter;
    painter.setStandardErrorFile(QProcess::nullDevice());
    painter.start(Installation::tool(u"pdftoppm"_s), {u"-f"_s, number, u"-l"_s, number, u"-singlefile"_s, u"-scale-to-x"_s,
                                  QString::number(qBound(1, width, 6000)), u"-scale-to-y"_s, u"-1"_s, path});
    if (!painter.waitForFinished(Patience)) {
        painter.kill();
        painter.waitForFinished();
        return {};
    }
    return QImage::fromData(painter.readAllStandardOutput(), "PPM");
}
