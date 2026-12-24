#include "rowheights.h"

#include <bit>
#include <cmath>

void RowHeights::assign(QList<float> heights)
{
    m_height = std::move(heights);
    m_measured.assign(m_height.size(), false);
    rebuild();
}

void RowHeights::insert(int first, const QList<float> &heights)
{
    QList<float> height;
    QList<bool> measured;
    height.reserve(m_height.size() + heights.size());
    measured.reserve(height.capacity());
    height << m_height.first(first) << heights << m_height.sliced(first);
    measured << m_measured.first(first) << QList<bool>(heights.size(), false) << m_measured.sliced(first);
    m_height = std::move(height);
    m_measured = std::move(measured);
    rebuild();
}

void RowHeights::remove(int first, int count)
{
    m_height.remove(first, count);
    m_measured.remove(first, count);
    rebuild();
}

double RowHeights::top(int row) const
{
    double sum = 0;
    for (int i = row; i > 0; i &= i - 1)
        sum += m_tree[i];
    return sum;
}

int RowHeights::rowAt(double y) const
{
    const int n = count();
    int row = 0;
    for (int step = n > 0 ? int(std::bit_floor(unsigned(n))) : 0; step > 0; step >>= 1) {
        if (row + step <= n && m_tree[row + step] <= y) {
            row += step;
            y -= m_tree[row];
        }
    }
    return qBound(0, row, qMax(0, n - 1));
}

bool RowHeights::measure(int row, double height)
{
    m_measured[row] = true;
    const double difference = height - m_height[row];
    if (std::abs(difference) < 0.01)
        return false;
    m_height[row] = float(height);
    for (int i = row + 1; i <= count(); i += i & -i)
        m_tree[i] += difference;
    return true;
}

void RowHeights::rebuild()
{
    const int n = count();
    m_tree.assign(n + 1, 0.0);
    for (int i = 1; i <= n; ++i) {
        m_tree[i] += m_height[i - 1];
        if (const int parent = i + (i & -i); parent <= n)
            m_tree[parent] += m_tree[i];
    }
}
