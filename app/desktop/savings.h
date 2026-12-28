#pragma once

#include <QtClassHelperMacros>

class QQuickWindow;

// Keeps the program small. It runs all day, most of the time without anybody looking.
namespace Savings
{
// Before anything else. Freed memory goes back to the system instead of staying with every thread that ever used some, and
// the system doesn't round it up to pages of two megabytes.
void begin();

// Before the application object. Only the driver of the graphics card that is used gets loaded. Laptops with two cards
// otherwise load both, which takes memory for nothing and wakes the one that sleeps. The first start has to show which
// one it is, and so does the first one after a change of cards.
void oneDriver();

// Remembers which one it was, and gives memory back while nobody looks at the window
void watch(QQuickWindow *window);

// As long as this lives, programs are started as usual: they would inherit the small pages
class Usual
{
public:
    Usual();
    ~Usual();
    Q_DISABLE_COPY_MOVE(Usual)
};
}
