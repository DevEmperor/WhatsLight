#include "benchmark.h"

#include "demochat.h"
#include "timeline/timelineview.h"

#include <QCoreApplication>
#include <QFile>
#include <QQuickWindow>
#include <QRandomGenerator>
#include <QTimer>
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <ctime>
#include <memory>

using namespace Qt::StringLiterals;

namespace {
void print(const QString &line)
{
    std::fprintf(stdout, "%s\n", qPrintable(line));
    std::fflush(stdout);
}

// Memory that belongs to this process alone, without shared libraries
double ownMemory()
{
    QFile file(u"/proc/self/smaps_rollup"_s);
    if (!file.open(QIODevice::ReadOnly))
        return 0;
    double kilobytes = 0;
    for (const QByteArray &line : file.readAll().split('\n')) {
        if (line.startsWith("Private_"))
            kilobytes += line.simplified().split(' ').value(1).toDouble();
    }
    return kilobytes / 1024;
}

QString memory()
{
    return u"%1 MB"_s.arg(ownMemory(), 0, 'f', 0);
}

class ThreadTime
{
public:
    void frame()
    {
        timespec now;
        clock_gettime(CLOCK_THREAD_CPUTIME_ID, &now);
        const double milliseconds = now.tv_sec * 1e3 + now.tv_nsec / 1e6;
        if (m_last >= 0)
            m_times.append(milliseconds - m_last);
        m_last = milliseconds;
    }
    QString summary()
    {
        std::ranges::sort(m_times);
        const auto at = [this](double part) {
            return QString::number(m_times.isEmpty() ? 0 : m_times[int((m_times.size() - 1) * part)], 'f', 2);
        };
        return at(0.5) + u" / "_s + at(0.99) + u" / "_s + at(1);
    }

private:
    double m_last = -1;
    QList<double> m_times;
};
} // namespace

Benchmark::Benchmark(QQuickWindow *window, TimelineView *view, DemoChat *chat, QObject *parent)
    : QObject(parent)
    , m_window(window)
    , m_view(view)
    , m_chat(chat)
{
}

void Benchmark::start()
{
    print(u"rows %1, memory at start %2"_s.arg(m_chat->count()).arg(memory()));
    wait(500, [this] { scroll(); });
}

void Benchmark::wait(int milliseconds, std::function<void()> then)
{
    QTimer::singleShot(milliseconds, this, std::move(then));
}

void Benchmark::check(const QString &name, bool passed, const QString &detail)
{
    print(u"%1 %2 %3"_s.arg(passed ? u"ok    "_s : u"FAILED"_s, name, detail));
    m_failed += !passed;
}

void Benchmark::run(const QString &name, std::function<bool(int)> step, std::function<void()> then)
{
    // The time a thread really computes. The time between frames says little here, because on an invisible screen
    // Qt waits up to 100 ms for an answer of the compositor.
    struct State {
        ThreadTime main;
        ThreadTime render; // only used by the render thread until the end
        int count = 0;
        QMetaObject::Connection connection;
        QMetaObject::Connection swapped;
    };
    const auto state = std::make_shared<State>();
    m_view->resetStatistics();
    state->swapped = connect(m_window, &QQuickWindow::frameSwapped, this, [state] { state->render.frame(); },
                             Qt::DirectConnection);
    state->connection = connect(m_window, &QQuickWindow::afterAnimating, this, [=, this] {
        state->main.frame();
        if (step(state->count++)) {
            m_window->update();
            return;
        }
        disconnect(state->connection);
        disconnect(state->swapped);
        QTimer::singleShot(250, this, [=, this] {
            const auto statistics = m_view->statistics();
            print(u"%1: %2 frames; milliseconds per frame (median / 99% / worst): main thread %3, render thread %4; "
                  "list alone %5, worst %6; items created %7, reused %8; memory %9"_s.arg(name)
                      .arg(state->count)
                      .arg(state->main.summary(), state->render.summary())
                      .arg(statistics.layoutTime / qMax(1, statistics.layouts), 0, 'f', 2)
                      .arg(statistics.slowestLayout, 0, 'f', 2)
                      .arg(statistics.created)
                      .arg(statistics.reused)
                      .arg(memory()));
            then();
        });
    });
    m_window->update();
}

void Benchmark::scroll()
{
    // Reading speed first, then as fast as somebody looks for something
    run(u"slow scroll"_s, [this](int frame) {
        m_view->scrollBy(-8);
        return frame < 600;
    }, [this] {
        run(u"fast scroll"_s, [this](int frame) {
            m_view->scrollBy(-120);
            return frame < 1500;
        }, [this] { wheel(); });
    });
}

void Benchmark::wheel()
{
    run(u"wheel"_s, [this](int frame) {
        if (frame % 8 == 0 && frame < 400)
            m_view->scrollSmoothlyBy(frame < 200 ? -100 : 100);
        return frame < 400 || m_view->moving();
    }, [this] { jump(); });
}

void Benchmark::jump()
{
    const auto random = std::make_shared<QRandomGenerator>(5);
    const auto row = std::make_shared<int>(-1);
    const auto wrong = std::make_shared<int>(0);
    run(u"jumps"_s, [=, this](int frame) {
        if (*row >= 0) {
            const QQuickItem *item = m_view->itemAtRow(*row);
            const double middle = item ? item->y() + item->implicitHeight() / 2 : -1e9;
            // Rows close to the ends cannot be in the middle
            if (!item || (std::abs(middle - m_view->height() / 2) > 1.5 && *row > 40 && *row < m_chat->count() - 40))
                ++*wrong;
        }
        *row = random->bounded(m_chat->count());
        m_view->showRow(*row);
        return frame < 300;
    }, [=, this] {
        check(u"300 jumps end at the right message"_s, *wrong == 0, u"(%1 wrong)"_s.arg(*wrong));
        settle();
    });
}

void Benchmark::settle()
{
    // Pictures arrive late, the shown message must not move because of that
    const int row = m_chat->count() / 2;
    m_view->showRow(row);
    wait(50, [=, this] {
        const QQuickItem *item = m_view->itemAtRow(row);
        const double before = item ? item->y() : -1;
        wait(700, [=, this] {
            const QQuickItem *now = m_view->itemAtRow(row);
            check(u"late pictures do not move the text"_s, now && std::abs(now->y() - before) < 0.6);
            insert();
        });
    });
}

void Benchmark::insert()
{
    const int row = m_view->firstVisibleRow() + 3;
    const QQuickItem *item = m_view->itemAtRow(row);
    const double before = item ? item->y() : -1;
    const int count = m_chat->count();
    m_chat->addOlder(2000);
    const int moved = row + m_chat->count() - count;
    m_chat->receive(u"This one arrives while you read older messages"_s);
    wait(80, [=, this] {
        const QQuickItem *now = m_view->itemAtRow(moved);
        check(u"older and new messages do not move the text"_s, now && std::abs(now->y() - before) < 0.6,
              now ? u"(%1 px)"_s.arg(now->y() - before) : u"(row gone)"_s);

        // A reaction above the visible part changes heights there
        const int above = m_view->firstVisibleRow() - 1;
        m_chat->react(above, u"🎂"_s);
        wait(80, [=, this] {
            const QQuickItem *after = m_view->itemAtRow(moved);
            check(u"a reaction above does not move the text"_s, after && std::abs(after->y() - before) < 0.6);
            m_view->showEnd();
            wait(80, [this] {
                m_chat->receive(u"And this one is shown right away"_s);
                wait(80, [this] {
                    const QQuickItem *last = m_view->itemAtRow(m_chat->count() - 1);
                    check(u"a new message is shown at the end"_s,
                          last && last->y() + last->implicitHeight() <= m_view->height() + 0.6);
                    resize();
                });
            });
        });
    });
}

void Benchmark::resize()
{
    const int row = m_chat->count() / 3;
    m_view->showRow(row);
    wait(80, [=, this] {
        const int first = m_view->firstVisibleRow();
        const int width = m_window->width();
        m_window->setWidth(width - 300);
        wait(200, [=, this] {
            check(u"a narrower window keeps the place"_s, std::abs(m_view->firstVisibleRow() - first) <= 2,
                  u"(row %1, before %2)"_s.arg(m_view->firstVisibleRow()).arg(first));
            m_window->setWidth(width);
            run(u"resizing"_s, [=, this](int frame) {
                m_window->setWidth(width - 2 * (frame % 100));
                return frame < 200;
            }, [this] { finish(); });
        });
    });
}

void Benchmark::finish()
{
    const auto statistics = m_view->statistics();
    print(u"end: %1 live items, %2 unused, memory %3"_s.arg(statistics.live).arg(statistics.pooled).arg(memory()));
    print(m_failed ? u"%1 checks failed"_s.arg(m_failed) : u"all checks passed"_s);
    QCoreApplication::exit(m_failed ? 1 : 0);
}
