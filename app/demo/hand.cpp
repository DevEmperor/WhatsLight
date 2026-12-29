#include "hand.h"

#include "desktop.h"
#include "messagetext.h"

#include <QAccessible>
#include <QAction>
#include <QDateTime>
#include <QFile>
#include <QGuiApplication>
#include <QKeySequence>
#include <QMenu>
#include <QMetaEnum>
#include <QPainter>
#include <QQmlEngine>
#include <QQuickItem>
#include <QSignalSpy>
#include <QTest>
#include <QWheelEvent>
#include <cstdio>

using namespace Qt::StringLiterals;

namespace {
// Children in the order they are painted, the one on top last
void collect(QQuickItem *item, QList<QQuickItem *> &found, bool hints)
{
    if (!item->isVisible() || item->opacity() == 0)
        return;
    if (!hints && item->parent() && item->parent()->inherits("QQuickToolTip"))
        return;
    found.append(item);
    QList<QQuickItem *> children = item->childItems();
    std::stable_sort(children.begin(), children.end(), [](QQuickItem *a, QQuickItem *b) { return a->z() < b->z(); });
    for (QQuickItem *child : std::as_const(children))
        collect(child, found, hints);
}

// Whether a list that cuts off its content hides this point of the item
bool cut(const QQuickItem *item, const QPointF &scene)
{
    for (const QQuickItem *parent = item->parentItem(); parent; parent = parent->parentItem()) {
        if (parent->clip() && !parent->contains(parent->mapFromScene(scene)))
            return true;
    }
    return false;
}

QString nameless(const QString &role, const QObject *object, const QPoint &at)
{
    QStringList path;
    for (; object && path.size() < 5; object = object->parent())
        path.append(QString::fromLatin1(object->metaObject()->className()).section(u"_QML"_s, 0, 0));
    return u"%1 at %2,%3 in %4: ?"_s.arg(role).arg(at.x()).arg(at.y()).arg(path.join(u" < "_s));
}
} // namespace

Hand::Hand(QQuickWindow *window, QObject *parent)
    : QObject(parent)
    , m_window(window)
{
}

void Hand::run(QQmlEngine *engine, const QString &name)
{
    QFile file(name);
    if (!file.open(QIODevice::ReadOnly))
        return;
    m_file = name;
    const QString code = u"(function(window, Core, Ui, Desktop, hand, Theme, Looks, Installation, Updater, Spelling) {%1\n})"_s.arg(QString::fromUtf8(file.readAll()));
    QJSValue function = engine->evaluate(code, name);
    QJSEngine::setObjectOwnership(this, QJSEngine::CppOwnership);
    QJSEngine::setObjectOwnership(m_window, QJSEngine::CppOwnership);
    const QJSValue result = function.isError()
        ? function
        : function.call({engine->newQObject(m_window), engine->singletonInstance<QJSValue>("WhatsLight", "Core"),
                         engine->singletonInstance<QJSValue>("WhatsLight", "Ui"),
                         engine->singletonInstance<QJSValue>("WhatsLight", "Desktop"), engine->newQObject(this),
                         engine->singletonInstance<QJSValue>("WhatsLight", "Theme"), engine->singletonInstance<QJSValue>("WhatsLight", "Looks"),
                         engine->singletonInstance<QJSValue>("WhatsLight", "Installation"), engine->singletonInstance<QJSValue>("WhatsLight", "Updater"),
                         engine->singletonInstance<QJSValue>("WhatsLight", "Spelling")});
    if (result.isError())
        qWarning().noquote() << "script:" << result.property(u"lineNumber"_s).toInt() << result.toString();
}

QQuickWindow *Hand::shown() const
{
    // A call has its own window, and a chat may have one
    for (QWindow *other : QGuiApplication::topLevelWindows()) {
        auto *quick = qobject_cast<QQuickWindow *>(other);
        if (quick && quick->isVisible() && (m_title.isEmpty() ? quick != m_window : quick->title().contains(m_title)))
            return quick;
    }
    return m_window;
}

QStringList Hand::windows() const
{
    QStringList titles;
    for (const QWindow *window : QGuiApplication::topLevelWindows()) {
        if (window->isVisible() && qobject_cast<const QQuickWindow *>(window))
            window->isActive() ? titles.prepend(window->title()) : titles.append(window->title());
    }
    return titles;
}

void Hand::resize(int width, int height)
{
    shown()->resize(width, height);
    wait(300);
    painted();
}

void Hand::closeWindow()
{
    shown()->close();
    wait(300);
}

QQuickItem *Hand::search(const QString &text, bool hints) const
{
    QList<QQuickItem *> items;
    collect(shown()->contentItem(), items, hints);
    // What is on top counts, whole matches before parts
    for (const bool whole : {true, false}) {
        for (auto it = items.crbegin(); it != items.crend(); ++it) {
            for (const char *name : {"text", "iconName", "hint", "placeholderText"}) {
                const QVariant value = (*it)->property(name);
                QString known = value.typeId() == QMetaType::QString ? value.toString() : QString();
                if (const auto *words = qobject_cast<MessageText *>(*it); words && words->message())
                    known = words->message()->text();
                if (known.isEmpty() || (whole ? known != text : !known.contains(text)))
                    continue;
                const QPointF at = middle(*it);
                if (QRectF(QPointF(), shown()->size()).contains(at) && !cut(*it, at))
                    return *it;
            }
        }
    }
    return nullptr;
}

QPointF Hand::middle(QQuickItem *item) const
{
    return item->mapToScene(QPointF(item->width() / 2, item->height() / 2));
}

void Hand::wait(int milliseconds)
{
    QTest::qWait(milliseconds);
}

void Hand::painted()
{
    QSignalSpy frames(shown(), &QQuickWindow::frameSwapped);
    shown()->update();
    if (frames.isEmpty() && !frames.wait(3000))
        qWarning() << "script: the window was not painted for three seconds";
}

void Hand::move(qreal x, qreal y)
{
    QTest::mouseMove(shown(), QPoint(int(x), int(y)));
    wait(60);
    painted();
}

void Hand::click(qreal x, qreal y, bool right)
{
    move(x, y);
    QTest::mouseClick(shown(), right ? Qt::RightButton : Qt::LeftButton, {}, QPoint(int(x), int(y)));
    wait(120);
}

void Hand::drag(qreal x, qreal y, qreal toX, qreal toY)
{
    move(x, y);
    QTest::mousePress(shown(), Qt::LeftButton, {}, QPoint(int(x), int(y)));
    for (int i = 1; i <= 10; ++i)
        QTest::mouseMove(shown(), QPoint(int(x + (toX - x) * i / 10), int(y + (toY - y) * i / 10)), 15);
    QTest::mouseRelease(shown(), Qt::LeftButton, {}, QPoint(int(toX), int(toY)));
    wait(120);
}

void Hand::wheel(qreal x, qreal y, int notches)
{
    const QPointF at(x, y);
    for (int i = 0; i < qAbs(notches); ++i) {
        QWheelEvent event(at, shown()->mapToGlobal(at), {}, QPoint(0, notches > 0 ? 120 : -120), Qt::NoButton, {}, Qt::NoScrollPhase, false);
        // Lists measure the speed of the wheel
        event.setTimestamp(quint64(QDateTime::currentMSecsSinceEpoch()));
        QCoreApplication::sendEvent(shown(), &event);
        wait(30);
    }
    // The way there is an animation, which only goes on while the window is painted
    painted();
    wait(200);
}

void Hand::swipe(qreal x, qreal y, int pixels, int times)
{
    const QPointF at(x, y);
    const auto send = [&](QPoint way, Qt::ScrollPhase phase) {
        QWheelEvent event(at, shown()->mapToGlobal(at), way, way * 8, Qt::NoButton, {}, phase, false);
        event.setTimestamp(quint64(QDateTime::currentMSecsSinceEpoch()));
        QCoreApplication::sendEvent(shown(), &event);
    };
    for (int i = 0; i < times; ++i) {
        send({0, pixels}, i ? Qt::ScrollUpdate : Qt::ScrollBegin);
        wait(8);
    }
    send({}, Qt::ScrollEnd);
    painted();
}

bool Hand::clickOn(const QString &text, bool right)
{
    // Not the hint of a button the pointer still rests on
    QQuickItem *item = search(text, false);
    if (!item) {
        qWarning().noquote() << "script: nothing to click with" << text;
        return false;
    }
    // A click on a list that still moves only stops it
    QPointF at = middle(item);
    for (int i = 0, same = 0; i < 40 && same < 2; ++i) {
        wait(25);
        painted();
        item = search(text, false);
        if (!item)
            break;
        same = middle(item) == at ? same + 1 : 0;
        at = middle(item);
    }
    click(at.x(), at.y(), right);
    return true;
}

bool Hand::hoverOn(const QString &text)
{
    QQuickItem *item = search(text);
    if (!item)
        return false;
    const QPointF at = middle(item);
    move(at.x(), at.y());
    return true;
}

bool Hand::sees(const QString &text)
{
    return search(text) != nullptr;
}

bool Hand::still() const
{
    const QList<QObject *> objects = shown()->findChildren<QObject *>();
    return std::ranges::none_of(objects, [](const QObject *object) {
        return object->inherits("QQuickPopup") && object->property("visible").toBool() != object->property("opened").toBool();
    });
}

void Hand::type(const QString &text)
{
    for (const QChar character : text)
        QTest::sendKeyEvent(QTest::Click, shown(), Qt::Key_unknown, QString(character), {});
    wait(80);
}

void Hand::press(const QString &keys)
{
    const QKeySequence sequence = QKeySequence::fromString(keys);
    for (int i = 0; i < sequence.count(); ++i)
        QTest::keyClick(shown(), sequence[i].key(), sequence[i].keyboardModifiers());
    wait(120);
}

QStringList Hand::spoken()
{
    if (!QAccessible::isActive()) {
        QAccessible::setActive(true);
        wait(200);
    }
    QStringList found;
    const auto walk = [&found](auto &&walk, QAccessibleInterface *from) -> void {
        if (!from || from->state().invisible)
            return;
        const QString role = QString::fromLatin1(QMetaEnum::fromType<QAccessible::Role>().valueToKey(from->role()));
        const QString name = from->text(QAccessible::Name);
        // Qt keeps the name of a password field to itself, its description is the placeholder
        const QString more = from->text(QAccessible::Description);
        const bool usable = from->actionInterface() && !from->actionInterface()->actionNames().isEmpty()
            && from->role() != QAccessible::ScrollBar && from->role() != QAccessible::Separator && from->role() != QAccessible::StaticText;
        if (!name.isEmpty() || (from->state().passwordEdit && !more.isEmpty())) {
            found.append(role + u": "_s + name + (more.isEmpty() ? QString() : u" ("_s + more + u')'));
        } else if (usable) {
            found.append(nameless(role, from->object(), from->rect().topLeft()));
        }
        for (int i = 0; i < from->childCount(); ++i)
            walk(walk, from->child(i));
    };
    walk(walk, QAccessible::queryAccessibleInterface(shown()));

    // What takes a click but says nothing about it is not in the tree at all
    QList<QQuickItem *> items;
    collect(shown()->contentItem(), items, true);
    for (QQuickItem *item : std::as_const(items)) {
        const bool clicked = std::ranges::any_of(item->children(), [](const QObject *child) {
            return child->inherits("QQuickTapHandler") && child->property("enabled").toBool()
                && child->property("acceptedButtons").value<Qt::MouseButtons>().testFlag(Qt::LeftButton);
        });
        if (!clicked)
            continue;
        // The item around it may speak for it, as in most rows
        const auto speaks = [](QQuickItem *who) {
            const QAccessibleInterface *from = who ? QAccessible::queryAccessibleInterface(who) : nullptr;
            return from && from->role() != QAccessible::NoRole && from->role() != QAccessible::Client;
        };
        if (!speaks(item) && !speaks(item->parentItem()))
            found.append(nameless(u"Silent"_s, item, item->mapToScene({}).toPoint()));
    }
    return found;
}

QStringList Hand::trayMenu() const
{
    QStringList found;
    // The colour of the first drawing. Where one is only half there says nothing
    QRgb colour = 0;
    const auto alike = [&colour](const QIcon &icon) {
        const QImage drawing = icon.pixmap(48, 1.0).toImage().convertToFormat(QImage::Format_ARGB32);
        for (int y = 0; y < drawing.height(); ++y) {
            for (int x = 0; x < drawing.width(); ++x) {
                const QRgb point = drawing.pixel(x, y);
                if (qAlpha(point) < 255)
                    continue;
                if (!colour)
                    colour = point;
                if (point != colour)
                    return false;
            }
        }
        return true;
    };
    const auto walk = [&](auto &&walk, const QMenu *menu, const QString &before) -> void {
        const QList<QAction *> entries = menu ? menu->actions() : QList<QAction *>();
        for (const QAction *entry : entries) {
            if (!entry->isVisible() || entry->isSeparator())
                continue;
            const bool drawn = !entry->icon().isNull() || entry->isCheckable();
            found.append(before + entry->text() + (!drawn ? u" ?"_s : alike(entry->icon()) ? QString() : u" !"_s));
            walk(walk, entry->menu(), before + entry->text() + u'/');
        }
    };
    walk(walk, Desktop::instance()->trayMenu(), {});
    return found;
}

bool Hand::trayClick(const QString &entry)
{
    const QMenu *menu = Desktop::instance()->trayMenu();
    const QStringList way = entry.split(u'/');
    for (qsizetype i = 0; menu && i < way.size(); ++i) {
        const QList<QAction *> entries = menu->actions();
        const auto at = std::ranges::find_if(entries, [&](const QAction *one) { return one->isVisible() && one->text() == way[i]; });
        if (at == entries.end())
            break;
        if (i + 1 == way.size()) {
            (*at)->trigger();
            wait(300);
            return true;
        }
        menu = (*at)->menu();
    }
    qWarning().noquote() << "script: the tray has no" << entry;
    return false;
}

void Hand::trayPicture(const QString &file, const QString &entry)
{
    QMenu *menu = Desktop::instance()->trayMenu();
    if (!menu)
        return;
    QPixmap picture = menu->grab();
    const QList<QAction *> entries = menu->actions();
    for (QAction *one : entries) {
        if (one->text() != entry || !one->menu())
            continue;
        menu->setActiveAction(one);
        const QPixmap left = menu->grab();
        const QPixmap right = one->menu()->grab();
        const qreal ratio = left.devicePixelRatio();
        const int top = menu->actionGeometry(one).top();
        const QSize size(menu->width() + one->menu()->width(), qMax(menu->height(), top + one->menu()->height()));
        picture = QPixmap(size * ratio);
        picture.setDevicePixelRatio(ratio);
        picture.fill(Qt::transparent);
        QPainter painter(&picture);
        painter.drawPixmap(0, 0, left);
        painter.drawPixmap(menu->width(), top, right);
    }
    picture.save(file);
}

void Hand::picture(const QString &file)
{
    if (!shown()->grabWindow().save(file))
        qWarning().noquote() << "script: no picture" << file;
}

void Hand::check(const QString &name, bool passed)
{
    std::printf("%s  %s\n", passed ? "ok    " : "FAILED", qPrintable(name));
    std::fflush(stdout);
    if (passed)
        return;
    // Without the keys of the desktop a window has no cursor either, which is not the fault of the program
    const QObject *item = shown()->activeFocusItem();
    std::printf("        the window is %s, the keys go to %s\n", shown()->isActive() ? "active" : "not active",
                item ? item->metaObject()->className() : "nothing");
    std::fflush(stdout);
    picture(m_file + u"-failed-%1.png"_s.arg(++m_failed));
}
