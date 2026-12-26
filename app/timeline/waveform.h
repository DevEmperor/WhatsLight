#pragma once

#include <QByteArray>
#include <QColor>
#include <QQuickItem>
#include <qqmlregistration.h>

// Bars of a voice message, drawn as one shape
class Waveform : public QQuickItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QByteArray samples READ samples WRITE setSamples NOTIFY changed)
    Q_PROPERTY(qreal progress READ progress WRITE setProgress NOTIFY changed)
    Q_PROPERTY(QColor color READ color WRITE setColor NOTIFY changed)
    Q_PROPERTY(QColor playedColor READ playedColor WRITE setPlayedColor NOTIFY changed)
    // Where it lies in the window. The bars are fitted to the pixels there, so it has to hear of a change
    Q_PROPERTY(qreal place READ place WRITE setPlace NOTIFY changed)

public:
    explicit Waveform(QQuickItem *parent = nullptr);

    QByteArray samples() const { return m_samples; }
    void setSamples(const QByteArray &samples) { set(m_samples, samples); }
    qreal progress() const { return m_progress; }
    void setProgress(qreal progress) { set(m_progress, progress); }
    QColor color() const { return m_color; }
    void setColor(const QColor &color) { set(m_color, color); }
    QColor playedColor() const { return m_playedColor; }
    void setPlayedColor(const QColor &color) { set(m_playedColor, color); }
    qreal place() const { return m_place; }
    void setPlace(qreal place) { set(m_place, place); }

Q_SIGNALS:
    void changed();

protected:
    QSGNode *updatePaintNode(QSGNode *old, UpdatePaintNodeData *) override;

private:
    template<typename T>
    void set(T &member, const T &value)
    {
        if (member == value)
            return;
        member = value;
        update();
        Q_EMIT changed();
    }

    QByteArray m_samples;
    qreal m_progress = 0;
    qreal m_place = 0;
    QColor m_color;
    QColor m_playedColor;
};
