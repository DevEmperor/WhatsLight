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

void PersonPicture::refresh()
{
    if (Core *core = Core::instance(); core && !m_person.isEmpty()) {
        const Core::Picture &picture = core->picture(m_person);
        m_url = Pictures::file(picture.path, -1, picture.version);
    } else {
        m_url.clear();
    }
    Q_EMIT changed();
}
