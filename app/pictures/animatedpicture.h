#pragma once

#include <QImage>
#include <QQuickItem>
#include <QTimer>
#include <memory>

struct Frames {
    struct Frame {
        QImage image;
        int milliseconds = 0;
    };
    QList<Frame> frames;
};

// A sticker or GIF. The decoded pictures are shared between all places that show the same file and are freed as soon
// as none of them is visible.
class AnimatedPicture : public QQuickItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString path READ path WRITE setPath NOTIFY pathChanged)
    Q_PROPERTY(bool playing READ playing WRITE setPlaying NOTIFY playingChanged)
    Q_PROPERTY(bool ready READ ready NOTIFY readyChanged)

public:
    explicit AnimatedPicture(QQuickItem *parent = nullptr);

    QString path() const { return m_path; }
    void setPath(const QString &path);
    bool playing() const { return m_playing; }
    void setPlaying(bool playing);
    bool ready() const { return m_frames && !m_frames->frames.isEmpty(); }

Q_SIGNALS:
    void pathChanged();
    void playingChanged();
    void readyChanged();

protected:
    void componentComplete() override;
    void itemChange(ItemChange change, const ItemChangeData &data) override;
    QSGNode *updatePaintNode(QSGNode *old, UpdatePaintNodeData *) override;

private:
    void load();
    void schedule();

    QString m_path;
    bool m_playing = true;
    std::shared_ptr<const Frames> m_frames;
    int m_current = 0;
    bool m_changed = false;
    QTimer m_timer;
};
