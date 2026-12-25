#pragma once

#include <QString>
#include <QVariantMap>

// Files on their way out. What is made for sending lies in a folder of its own and is removed with the next start.
namespace Outbox {
// Removes the files of the last time
void clear();
// "Image" or "Video", with the time in its name
QString newFile(const QString &kind, const QString &ending);

// A picture in the size WhatsApp sends, without what the camera wrote into it. Returns the original if it cannot be read.
QString picture(const QString &path, bool hd);

// Makes a video that every phone can play, if it is not one already or something about it changes.
// edits: from and to in seconds, mute, gif, note for a round message. Returns nothing if it does not work, with the reason in error.
QString video(const QString &path, const QVariantMap &edits, bool hd, QString *error);

// Whether files of this kind have to go through video(), whatever is done with them
bool needsVideo(const QString &path);
}
