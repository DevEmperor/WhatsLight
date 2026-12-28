#include "outbox.h"

#include "installation.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QImageReader>
#include <QImageWriter>
#include <QLoggingCategory>
#include <QMimeDatabase>
#include <QProcess>
#include <QStandardPaths>
#include <QUuid>
#include <QtEndian>

#include <algorithm>

using namespace Qt::StringLiterals;

namespace {
Q_LOGGING_CATEGORY(lcOutbox, "whatslight.outbox")

// The longest edge WhatsApp sends pictures with, normally and in HD
constexpr int normalEdge = 1600;
constexpr int hdEdge = 4096;

QString allFolders()
{
    return QStandardPaths::writableLocation(QStandardPaths::CacheLocation) + u"/outbox"_s;
}

// Each running program has its own, a demo must not clean up behind the real one
QString folder()
{
    const QString folder = allFolders() + u'/' + QString::number(QCoreApplication::applicationPid());
    QDir().mkpath(folder);
    return folder;
}

QString mimeOf(const QString &path)
{
    return QMimeDatabase().mimeTypeForFile(path).name();
}

// Most pictures that could be see-through are not, and a JPEG is much smaller
bool seeThrough(const QImage &image)
{
    if (!image.hasAlphaChannel())
        return false;
    const QImage mask = image.convertToFormat(QImage::Format_Alpha8);
    for (int y = 0; y < mask.height(); ++y) {
        const uchar *line = mask.constScanLine(y);
        if (std::any_of(line, line + mask.width(), [](uchar alpha) { return alpha < 255; }))
            return true;
    }
    return false;
}

// Many recorders write the index of an MP4 file last. Phones want to play while it still loads, some refuse such a file.
// The engine moves the index in what it has in memory as a whole (LARGE in more/sending.rs), larger files are up to us.
bool hasIndexLast(const QString &path)
{
    constexpr qint64 inMemory = 48 << 20;
    QFile file(path);
    if (file.size() <= inMemory || !file.open(QIODevice::ReadOnly))
        return false;
    // The parts of the file, each with its length and kind in front
    for (qint64 at = 0; at >= 0 && file.seek(at);) {
        const QByteArray head = file.read(16);
        if (head.size() < 8 || head.sliced(4, 4) == "moov")
            return false;
        if (head.sliced(4, 4) == "mdat")
            return true;
        quint64 length = qFromBigEndian<quint32>(head.constData());
        if (length == 1 && head.size() == 16)
            length = qFromBigEndian<quint64>(head.constData() + 8);
        if (length < 8 || length > quint64(file.size() - at))
            return false;
        at += qint64(length);
    }
    return false;
}

bool runFfmpeg(const QStringList &arguments, const QString &target, QString *error)
{
    QProcess ffmpeg;
    ffmpeg.start(Installation::tool(u"ffmpeg"_s), arguments + QStringList{target});
    if (!ffmpeg.waitForStarted()) {
        *error = u"ffmpeg is not installed"_s;
        return false;
    }
    ffmpeg.waitForFinished(-1);
    if (ffmpeg.exitStatus() == QProcess::NormalExit && ffmpeg.exitCode() == 0)
        return true;
    const QByteArray said = ffmpeg.readAllStandardError().trimmed();
    qCWarning(lcOutbox) << "ffmpeg:" << said.left(400);
    *error = QString::fromUtf8(said.mid(said.lastIndexOf('\n') + 1));
    QFile::remove(target);
    return false;
}
}

void Outbox::clear()
{
    const QFileInfoList left = QDir(allFolders()).entryInfoList(QDir::AllEntries | QDir::NoDotAndDotDot);
    for (const QFileInfo &entry : left) {
        const qint64 owner = entry.fileName().toLongLong();
        // The number may belong to another program by now
        QFile command(u"/proc/%1/cmdline"_s.arg(owner));
        if (owner > 0 && owner != QCoreApplication::applicationPid() && command.open(QIODevice::ReadOnly) && command.readAll().contains("whatslight"))
            continue;
        if (entry.isDir())
            QDir(entry.filePath()).removeRecursively();
        else
            QFile::remove(entry.filePath());
    }
}

QString Outbox::newFile(const QString &kind, const QString &ending)
{
    const QString time = QDateTime::currentDateTime().toString(u"yyyy-MM-dd 'at' HH.mm.ss"_s);
    const QString id = QUuid::createUuid().toString(QUuid::Id128).left(4);
    return folder() + u"/%1 %2 %3.%4"_s.arg(kind, time, id, ending);
}

QString Outbox::picture(const QString &path, bool hd)
{
    QImageReader reader(path);
    reader.setAutoTransform(true);
    reader.setDecideFormatFromContent(true);
    const QByteArray format = reader.format();
    if (!reader.canRead() || format == "gif" || format == "svg" || reader.supportsAnimation())
        return path;
    const int longest = hd ? hdEdge : normalEdge;
    const QSize size = reader.size();
    if (size.isValid() && qMax(size.width(), size.height()) > longest)
        reader.setScaledSize(size.scaled(longest, longest, Qt::KeepAspectRatio));
    QImage image = reader.read();
    if (image.isNull())
        return path;
    // A new picture has none of the notes of the old one
    const bool clear = seeThrough(image);
    QImage clean = image.convertToFormat(clear ? QImage::Format_ARGB32 : QImage::Format_RGB32);
    for (const QString &key : clean.textKeys())
        clean.setText(key, {});
    const QString target = newFile(u"Image"_s, clear ? u"png"_s : u"jpg"_s);
    QImageWriter writer(target, clear ? "png" : "jpeg");
    if (!clear) {
        writer.setQuality(hd ? 92 : 88);
        writer.setOptimizedWrite(true);
    }
    return writer.write(clean) ? target : path;
}

bool Outbox::needsVideo(const QString &path)
{
    const QString mime = mimeOf(path);
    return mime == "image/gif"_L1 || (mime.startsWith("video/"_L1) && mime != "video/mp4"_L1);
}

QString Outbox::video(const QString &path, const QVariantMap &edits, bool hd, QString *error)
{
    const double from = edits.value(u"from"_s).toDouble();
    const double to = edits.value(u"to"_s).toDouble();
    const bool gif = edits.value(u"gif"_s).toBool() || mimeOf(path) == "image/gif"_L1;
    const bool mute = edits.value(u"mute"_s).toBool() || gif;
    const bool note = edits.value(u"note"_s).toBool();
    const bool asItIs = from <= 0 && to <= 0 && !mute && !note && !needsVideo(path);
    if (asItIs && !hasIndexLast(path))
        return path;

    const QString target = newFile(u"Video"_s, u"mp4"_s);
    QStringList arguments{u"-nostdin"_s, u"-hide_banner"_s, u"-v"_s, u"error"_s, u"-y"_s};
    if (asItIs) {
        // Only the index moves, picture and sound stay the same
        arguments << u"-i"_s << path << u"-map"_s << u"0:v:0"_s << u"-map"_s << u"0:a:0?"_s << u"-c"_s << u"copy"_s
                  << u"-map_metadata"_s << u"-1"_s << u"-movflags"_s << u"+faststart"_s;
        return runFfmpeg(arguments, target, error) ? target : path;
    }
    if (from > 0)
        arguments << u"-ss"_s << QString::number(from, 'f', 3);
    if (to > from)
        arguments << u"-t"_s << QString::number(to - from, 'f', 3);
    arguments << u"-i"_s << path;
    if (mute)
        arguments << u"-an"_s;
    else
        arguments << u"-c:a"_s << u"aac"_s << u"-b:a"_s << u"128k"_s << u"-ac"_s << u"2"_s;
    // Phones want even edges and 4:2:0. A round message is a small square of one minute at most.
    const int longest = hd ? 1920 : 1280;
    const QString shape = note ? u"crop='min(iw,ih)':'min(iw,ih)',scale=480:480"_s
        : u"scale='if(gte(iw,ih),min(%1,iw),-2)':'if(gte(iw,ih),-2,min(%1,ih))',scale='trunc(iw/2)*2':'trunc(ih/2)*2'"_s.arg(longest);
    if (note)
        arguments << u"-t"_s << u"60"_s;
    arguments << u"-map_metadata"_s << u"-1"_s << u"-c:v"_s << u"libx264"_s << u"-preset"_s << u"veryfast"_s << u"-crf"_s
              << (hd ? u"20"_s : u"23"_s) << u"-pix_fmt"_s << u"yuv420p"_s << u"-vf"_s << shape << u"-movflags"_s << u"+faststart"_s;
    return runFfmpeg(arguments, target, error) ? target : QString();
}
