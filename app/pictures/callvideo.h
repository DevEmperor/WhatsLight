#pragma once

#include <QQuickItem>

// The newest picture of one side of a video call
class CallVideo : public QQuickItem
{
    Q_OBJECT
    QML_ELEMENT
    // "local", "remote" or the id of a person in a group call
    Q_PROPERTY(QString slot MEMBER m_slot NOTIFY slotChanged)
    // Fills the item and cuts off the rest instead of showing the whole picture
    Q_PROPERTY(bool fill MEMBER m_fill NOTIFY slotChanged)
    Q_PROPERTY(bool mirrored MEMBER m_mirrored NOTIFY slotChanged)
    Q_PROPERTY(bool active READ active NOTIFY activeChanged)

public:
    explicit CallVideo(QQuickItem *parent = nullptr);
    bool active() const { return m_active; }

Q_SIGNALS:
    void slotChanged();
    void activeChanged();

protected:
    QSGNode *updatePaintNode(QSGNode *old, UpdatePaintNodeData *) override;

private:
    void refresh();

    QString m_slot;
    bool m_fill = true;
    bool m_mirrored = false;
    bool m_active = false;
    bool m_changed = true;
};
