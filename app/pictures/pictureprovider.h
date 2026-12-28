#pragma once

#include <QColor>
#include <QObject>
#include <QQuickAsyncImageProvider>
#include <QThreadPool>
#include <qqmlregistration.h>

// Pictures from files and small previews from the core, decoded in the background and only as large as they are shown.
// Corners are cut while decoding, which costs far less than a shader for every picture in a list.
class PictureProvider : public QQuickAsyncImageProvider
{
public:
    PictureProvider();
    void stop();
    QQuickImageResponse *requestImageResponse(const QString &id, const QSize &requestedSize) override;

private:
    QThreadPool m_threads;
};

// Addresses for PictureProvider
class Pictures : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

public:
    using QObject::QObject;

    // Fills the size it is shown in and cuts off the rest. The radius counts pixels of the screen, -1 makes a circle.
    Q_INVOKABLE static QString file(const QString &path, int radius = 0, int version = 0);
    // The same with a picture out of a video, up to 800 pixels long unless a side says how long
    Q_INVOKABLE static QString still(const QString &path, int radius = 0, int side = 0);
    // Keeps the whole picture
    Q_INVOKABLE static QString whole(const QString &path);
    // Which corners are round, for a picture that fills one side of a box
    enum Corners { All, Top, Right };
    Q_ENUM(Corners)
    // The small preview of a message, by its key
    Q_INVOKABLE static QString preview(const QString &key, int radius = 0, Pictures::Corners corners = All);
    // The same for the first page of a document, cut at the bottom
    Q_INVOKABLE static QString page(const QString &key, int radius = 0);
    // A page of a PDF, counted from 1
    Q_INVOKABLE static QString sheet(const QString &path, int number);
    // The pattern behind the messages in one colour
    Q_INVOKABLE static QString tile(const QColor &color);
    // A QR code from its dark and light points, one letter each
    Q_INVOKABLE static QString qr(const QString &bits, const QString &color);
};
