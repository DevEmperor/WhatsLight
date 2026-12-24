#pragma once

#include <QString>

// Paints the photos of the made-up chats into <folder>/state/pictures, where the core's demo looks for them
void writeDemoPictures(const QString &folder);
// Landscapes for the benchmark, <folder>/photo-<number>.jpg
void writeDemoPhotos(const QString &folder, int count);
