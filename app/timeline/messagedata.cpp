#include "messagedata.h"

void MessageData::setSource(TimelineSource *source)
{
    if (m_source != source)
        bind(source, m_row);
}

void MessageData::setRow(int row)
{
    if (m_row != row)
        bind(m_source, row);
}

void MessageData::bind(TimelineSource *source, int row)
{
    m_source = source;
    m_row = row;
    Q_EMIT changed();
}

const Message &MessageData::message() const
{
    static const Message empty;
    return m_source && m_row >= 0 && m_row < m_source->count() ? m_source->at(m_row) : empty;
}
