#pragma once

#include "message.h"

#include <QObject>

// Rows of one chat, oldest first. The view asks for single rows and never copies the list.
class TimelineSource : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_UNCREATABLE("Provided by the application")
    Q_PROPERTY(int count READ count NOTIFY countChanged)

public:
    using QObject::QObject;

    virtual int count() const = 0;
    virtual const Message &at(int row) const = 0;
    // Label of the day a row belongs to, for the chip that floats while scrolling
    virtual QString dayLabel(int row) const = 0;

Q_SIGNALS:
    void countChanged();
    void rowsInserted(int first, int count);
    void rowsRemoved(int first, int count);
    void rowChanged(int row);
    void reset();
};
