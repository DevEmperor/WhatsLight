#pragma once

#include <QList>

// Heights of all rows with fast sums (Fenwick tree): the position of any row and the row at any position are found
// in a few steps, however long the chat is. A height is an estimate until the row has been shown once.
class RowHeights
{
public:
    int count() const { return int(m_height.size()); }
    void assign(QList<float> heights);
    void insert(int first, const QList<float> &heights);
    void remove(int first, int count);

    double height(int row) const { return m_height[row]; }
    // Sum of all rows before this one
    double top(int row) const;
    double total() const { return top(count()); }
    // Row at this position, limited to existing rows
    int rowAt(double y) const;

    bool isMeasured(int row) const { return m_measured[row]; }
    // Returns whether the height differs from the known one
    bool measure(int row, double height);
    void forget(int row) { m_measured[row] = false; }

private:
    void rebuild();

    QList<float> m_height;
    QList<bool> m_measured;
    QList<double> m_tree;
};
