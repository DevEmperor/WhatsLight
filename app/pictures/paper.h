#pragma once

#include <QImage>
#include <QObject>
#include <QProcess>
#include <QVariantList>
#include <memory>
#include <qqmlregistration.h>

// The pages of a PDF and their sizes. Programs of Poppler read the file, so a damaged one cannot take WhatsLight down.
class Paper : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString path READ path WRITE setPath NOTIFY changed)
    // {width, height} of each page in points
    Q_PROPERTY(QVariantList sheets READ sheets NOTIFY changed)
    Q_PROPERTY(bool failed READ failed NOTIFY changed)

public:
    using QObject::QObject;

    QString path() const { return m_path; }
    void setPath(const QString &path);
    QVariantList sheets() const { return m_sheets; }
    bool failed() const { return m_failed; }

    static QVariantList read(const QString &facts);
    // One page as wide as asked for. Takes a moment, so not for the thread of the window.
    static QImage draw(const QString &path, int sheet, int width);

Q_SIGNALS:
    void changed();

private:
    QString m_path;
    QVariantList m_sheets;
    bool m_failed = false;
    std::unique_ptr<QProcess> m_reader;
};
