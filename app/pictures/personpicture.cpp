#include "personpicture.h"

#include "core.h"
#include "pictureprovider.h"

PersonPicture::PersonPicture(QObject *parent)
    : QObject(parent)
{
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
    // Only now it is known to which window this belongs
    if (!m_core) {
        m_core = Core::of(this);
        if (m_core) {
            connect(m_core, &Core::pictureChanged, this, [this](const QString &id) {
                if (id == m_person)
                    refresh();
            });
        }
    }
    if (m_core && !m_person.isEmpty()) {
        const Core::Picture usual = m_core->picture(m_person);
        const Core::Picture large = m_large ? m_core->largePicture(m_person) : Core::Picture();
        const Core::Picture &picture = large.path.isEmpty() ? usual : large;
        m_url = Pictures::file(picture.path, m_radius, picture.version);
    } else {
        m_url.clear();
    }
    Q_EMIT changed();
}
