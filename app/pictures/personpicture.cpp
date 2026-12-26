#include "personpicture.h"

#include "core.h"
#include "pictureprovider.h"

PersonPicture::PersonPicture(QObject *parent)
    : QObject(parent)
{
    if (Core *core = Core::instance()) {
        connect(core, &Core::pictureChanged, this, [this](const QString &id) {
            if (id == m_person)
                refresh();
        });
    }
}

void PersonPicture::setPerson(const QString &person)
{
    if (m_person == person)
        return;
    m_person = person;
    refresh();
}

void PersonPicture::setLarge(bool large)
{
    if (m_large == large)
        return;
    m_large = large;
    refresh();
}

void PersonPicture::setRadius(int radius)
{
    if (m_radius == radius)
        return;
    m_radius = radius;
    refresh();
}

void PersonPicture::refresh()
{
    if (Core *core = Core::instance(); core && !m_person.isEmpty()) {
        const Core::Picture usual = core->picture(m_person);
        const Core::Picture large = m_large ? core->largePicture(m_person) : Core::Picture();
        const Core::Picture &picture = large.path.isEmpty() ? usual : large;
        m_url = Pictures::file(picture.path, m_radius, picture.version);
    } else {
        m_url.clear();
    }
    Q_EMIT changed();
}
