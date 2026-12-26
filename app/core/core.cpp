#include "core.h"

#include "whatslight_core.h"

#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlEngine>

using namespace Qt::StringLiterals;

namespace {
Core *theCore = nullptr;

// Values that were never set would make "undefined" out of every binding, and no binding would notice the first one
constexpr const char *values[] = {"link", "me", "settings", "chat", "info", "statuses", "communities", "call", "voice",
                                  "devices", "speech", "invite", "preview", "uploads", "stickers", "gifs", "privacy", "storage",
                                  "counts", "more", "library", "files", "accounts"};
constexpr const char *lists[] = {"chats", "contacts", "found", "starred", "chat_starred", "calls"};
} // namespace

Core::Core(QObject *parent)
    : QObject(parent)
#if QT_VERSION >= QT_VERSION_CHECK(6, 11, 0)
    , m_state(QQmlPropertyMap::create(this))
#else
    , m_state(new QQmlPropertyMap(this))
#endif
    , m_timeline(new LiveTimeline(this))
{
    theCore = this;
    for (const char *name : values)
        m_state->insert(QString::fromLatin1(name), QVariant::fromValue(nullptr));
    for (const char *name : lists)
        m_lists.insert(QString::fromLatin1(name), new RowModel(this));
}

Core::~Core()
{
    stop();
    theCore = nullptr;
}

Core *Core::instance()
{
    return theCore;
}

Core *Core::create(QQmlEngine *, QJSEngine *)
{
    QJSEngine::setObjectOwnership(theCore, QJSEngine::CppOwnership);
    return theCore;
}

void Core::start(const QVariantMap &options)
{
    m_demo = options.value(u"demo"_s).toBool();
    const auto changed = [](void *context, const char *json, size_t length) {
        // Reading JSON takes a moment for a long list, so it happens on the core's thread
        const QJsonArray changes = QJsonDocument::fromJson(QByteArray::fromRawData(json, qsizetype(length))).array();
        auto *core = static_cast<Core *>(context);
        QMetaObject::invokeMethod(core, [core, changes] { core->apply(changes); }, Qt::QueuedConnection);
    };
    const auto frame = [](void *context, const char *slot, uint32_t width, uint32_t height, const uint8_t *rgba) {
        QImage image;
        if (rgba)
            image = QImage(rgba, int(width), int(height), QImage::Format_RGBA8888_Premultiplied).copy();
        auto *core = static_cast<Core *>(context);
        QMetaObject::invokeMethod(
            core,
            [core, name = QString::fromUtf8(slot), image] {
                if (image.isNull())
                    core->m_callPictures.remove(name);
                else
                    core->m_callPictures.insert(name, image);
                Q_EMIT core->callPictureChanged(name);
            },
            Qt::QueuedConnection);
    };
    m_core = whatslight_start(QJsonDocument::fromVariant(options).toJson(QJsonDocument::Compact).constData(), this, changed,
                           frame);
}

void Core::stop()
{
    if (m_core)
        whatslight_stop(std::exchange(m_core, nullptr));
}

// Compiled QML hands over lists and objects of a script as they are, and JSON knows nothing of those
static QVariant plain(const QVariant &value)
{
    if (value.metaType() == QMetaType::fromType<QJSValue>())
        return plain(value.value<QJSValue>().toVariant());
    if (value.metaType() == QMetaType::fromType<QVariantList>()) {
        QVariantList list = value.toList();
        for (QVariant &entry : list)
            entry = plain(entry);
        return list;
    }
    if (value.metaType() == QMetaType::fromType<QVariantMap>()) {
        QVariantMap map = value.toMap();
        for (QVariant &entry : map)
            entry = plain(entry);
        return map;
    }
    return value;
}

void Core::send(const QVariantMap &request)
{
    if (!m_core)
        return;
    QJsonObject object;
    for (auto it = request.begin(); it != request.end(); ++it) {
        // Something undefined counts as left out
        const QVariant value = plain(*it);
        if (value.isValid())
            object.insert(it.key(), QJsonValue::fromVariant(value));
    }
    whatslight_send(m_core, QJsonDocument(object).toJson(QJsonDocument::Compact).constData());
}

const Core::Picture &Core::ask(QHash<QString, Picture> &pictures, const QString &id, const QString &request)
{
    Picture &picture = pictures[id];
    if (!picture.asked && !id.isEmpty() && m_core) {
        picture.asked = true;
        send({{u"do"_s, request}, {u"id"_s, id}});
    }
    return picture;
}

const Core::Picture &Core::picture(const QString &id)
{
    return ask(m_pictures, id, u"avatar"_s);
}

const Core::Picture &Core::largePicture(const QString &id)
{
    return ask(m_largePictures, id, u"avatar_large"_s);
}

void Core::apply(const QJsonArray &changes)
{
    for (const QJsonValue &value : changes) {
        const QJsonObject change = value.toObject();
        if (const QString name = change[u"set"].toString(); !name.isEmpty()) {
            m_state->insert(name, change[u"to"].toVariant());
        } else if (const QString name = change[u"list"].toString(); !name.isEmpty()) {
            if (name == "timeline"_L1)
                m_timeline->apply(change);
            else if (RowModel *list = m_lists.value(name))
                list->apply(change);
        } else if (const QString name = change[u"event"].toString(); !name.isEmpty()) {
            const QVariantMap data = change[u"with"].toObject().toVariantMap();
            if (name == "picture"_L1 || name == "picture_large"_L1) {
                const QString id = data.value(u"id"_s).toString();
                Picture &picture = (name == "picture"_L1 ? m_pictures : m_largePictures)[id];
                picture.path = data.value(u"path"_s).toString();
                picture.version = data.value(u"version"_s).toInt();
                Q_EMIT pictureChanged(id);
            } else {
                // The same person may show another picture to another account, or none
                if (name == "account_shown"_L1) {
                    m_pictures.clear();
                    m_largePictures.clear();
                }
                Q_EMIT happened(name, data);
            }
        }
    }
}
