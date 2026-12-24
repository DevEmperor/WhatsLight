#pragma once

#include <QQuickAsyncImageProvider>
#include <QThreadPool>

// Paints pictures for the made-up chats, with a delay like files that still have to be decoded
class DemoImages : public QQuickAsyncImageProvider
{
public:
    DemoImages();
    QQuickImageResponse *requestImageResponse(const QString &id, const QSize &requestedSize) override;
    // Painting has to end before the application object is gone
    void stop();

private:
    QThreadPool m_threads;
};
