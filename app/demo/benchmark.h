#pragma once

#include <QObject>
#include <QString>
#include <functional>

class DemoChat;
class QQuickWindow;
class TimelineView;

// Measures and checks the message list in the running program and ends it afterwards. The exit code is 1 if a
// check fails.
class Benchmark : public QObject
{
public:
    Benchmark(QQuickWindow *window, TimelineView *view, DemoChat *chat, QObject *parent = nullptr);
    void start();

private:
    // Calls step before every frame until it returns false, then prints how long the frames took
    void run(const QString &name, std::function<bool(int frame)> step, std::function<void()> then);
    void wait(int milliseconds, std::function<void()> then);
    void check(const QString &name, bool passed, const QString &detail = {});
    void scroll();
    void wheel();
    void jump();
    void settle();
    void insert();
    void resize();
    void finish();

    QQuickWindow *m_window;
    TimelineView *m_view;
    DemoChat *m_chat;
    int m_failed = 0;
};
