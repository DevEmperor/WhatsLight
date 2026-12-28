//! What people and chats are called.

use std::collections::HashMap;
use std::path::PathBuf;

use engine::i18n::Locale;
use engine::markup::{self, Mention};
use engine::model::{Chat, Contact, Content, Message, phone_of};

use crate::app::App;

pub(crate) const LOCALE: Locale = Locale::English;

/// Number of colours the names in groups have, see Theme.qml.
const COLOURS: u32 = 12;
/// Of our own name, see Theme.person in Theme.qml.
const OWN_COLOUR: u32 = 255;

/// The colour stays the same for a person in every chat.
pub(crate) fn colour(id: &str) -> u32 {
    let hash = id.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
    (hash >> 8) % COLOURS
}

fn present(name: Option<&str>) -> Option<&str> {
    name.map(str::trim).filter(|name| !name.is_empty())
}

impl App {
    pub(crate) fn chat(&self, id: &str) -> Option<&Chat> {
        self.chat_index.get(id).and_then(|index| self.chats.get(*index)).filter(|chat| chat.id == id)
    }

    pub(crate) fn chat_mut(&mut self, id: &str) -> Option<&mut Chat> {
        let index = *self.chat_index.get(id)?;
        self.chats.get_mut(index).filter(|chat| chat.id == id)
    }

    /// Call after chats were added, removed or sorted.
    pub(crate) fn index_chats(&mut self) {
        self.chat_index =
            self.chats.iter().enumerate().map(|(index, chat)| (chat.id.clone(), index)).collect::<HashMap<_, _>>();
    }

    pub(crate) fn is_me(&self, id: &str) -> bool {
        self.me.as_deref() == Some(id) || self.me_lid.as_deref() == Some(id)
    }

    /// Every id a member list may have us under.
    pub(crate) fn our_ids(&self) -> Vec<&str> {
        [self.me.as_deref(), self.me_lid.as_deref()].into_iter().flatten().collect()
    }

    /// The colour of a name. Our own one is the accent, which only the interface knows.
    pub(crate) fn colour_of(&self, id: &str) -> u32 {
        if self.is_me(id) { OWN_COLOUR } else { colour(id) }
    }

    /// Name of a person. Somebody who is not in the address book has the name they gave themselves, with a tilde.
    pub(crate) fn person(&self, id: &str, hint: Option<&str>) -> String {
        if self.is_me(id) {
            return "You".into();
        }
        self.known_person(id, hint).unwrap_or_else(|| match phone_of(id) {
            Some(digits) => engine::util::phone(digits),
            None if engine::model::is_bot(id) => "AI assistant".into(),
            None => "Unknown".into(),
        })
    }

    fn known_person(&self, id: &str, hint: Option<&str>) -> Option<String> {
        let contact = self.contacts.get(id);
        if let Some(name) = present(contact.and_then(|contact| contact.full_name.as_deref())) {
            return Some(name.to_owned());
        }
        // A name that is only a number says less than the number itself
        let says_more = |name: &&str| !engine::model::is_number_only(name);
        let own = present(contact.and_then(|contact| contact.push_name.as_deref())).filter(says_more);
        if let Some(name) = own.or(present(hint).filter(says_more)) {
            return Some(format!("~{}", name.trim_start_matches('~')));
        }
        self.chat(id)
            .map(|chat| chat.name.as_str())
            .filter(|name| !name.is_empty())
            .filter(says_more)
            .map(str::to_owned)
    }

    /// First name, for rows with little space.
    pub(crate) fn short(&self, id: &str, hint: Option<&str>) -> String {
        let name = self.person(id, hint);
        if self.is_me(id) || name.starts_with('+') {
            return name;
        }
        if let Some(first) = self.contacts.get(id).and_then(Contact::first_name) {
            return first.to_owned();
        }
        name.split_whitespace().next().unwrap_or(&name).to_owned()
    }

    pub(crate) fn title(&self, chat: &Chat) -> String {
        if chat.is_group() {
            if chat.name.trim().is_empty() || (chat.name == "Group" && !chat.group_subject_known) {
                let members = self.members_line(chat);
                return if members.is_empty() { "Group".into() } else { members };
            }
            if chat.is_default_sub_group && chat.name.trim().eq_ignore_ascii_case("announcements") {
                let community =
                    chat.parent_group_jid.as_ref().and_then(|id| self.communities.iter().find(|one| one.id == *id));
                if let Some(community) = community.filter(|community| !community.name.trim().is_empty()) {
                    return format!("{} · Announcements", community.name);
                }
            }
            return chat.name.clone();
        }
        if self.is_me(&chat.id) {
            return match present(self.me_name.as_deref()) {
                Some(name) => format!("{name} (You)"),
                None => "You".into(),
            };
        }
        if chat.is_channel() && !chat.name.is_empty() {
            return chat.name.clone();
        }
        self.person(&chat.id, None)
    }

    pub(crate) fn title_of(&self, id: &str) -> String {
        match self.chat(id) {
            Some(chat) => self.title(chat),
            None => self.person(id, None),
        }
    }

    /// "Anna, Ben, +49 …, You", for the line under a group's name.
    pub(crate) fn members_line(&self, chat: &Chat) -> String {
        let mut names = Vec::new();
        let mut numbers = Vec::new();
        let mut us = false;
        let mut seen = std::collections::HashSet::new();
        for id in chat.participants.iter().filter(|id| seen.insert(id.as_str())) {
            if self.is_me(id) {
                us = true;
                continue;
            }
            let name = self.short(id, None);
            if name.starts_with('+') || name == "Unknown" {
                numbers.push(name);
            } else {
                names.push(name.trim_start_matches('~').to_owned());
            }
        }
        names.sort_by_key(|name| name.to_lowercase());
        numbers.sort();
        names.extend(numbers);
        if us {
            names.push("You".into());
        }
        names.join(", ")
    }

    pub(crate) fn mention_name(&self, id: &str) -> String {
        if id == engine::mentions::ALL_ID {
            return engine::mentions::ALL_USER.to_owned();
        }
        if self.is_me(id) {
            return present(self.me_name.as_deref()).unwrap_or("You").to_owned();
        }
        self.person(id, None).trim_start_matches('~').to_owned()
    }

    pub(crate) fn mentions(&self, list: &[engine::model::MentionRef]) -> Vec<Mention> {
        list.iter()
            .map(|mention| Mention { user: mention.user.clone(), name: self.mention_name(&mention.id) })
            .collect()
    }

    /// Replaces `@4915…` in a preview, which has no list of mentions, with the name.
    pub(crate) fn name_tokens(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(at) = rest.find('@') {
            out.push_str(&rest[..=at]);
            let after = &rest[at + 1..];
            let digits = after.find(|c: char| !c.is_ascii_digit()).unwrap_or(after.len());
            let phone = format!("{}@s.whatsapp.net", &after[..digits]);
            let lid = format!("{}@lid", &after[..digits]);
            let id = [phone, lid]
                .into_iter()
                .find(|id| digits >= 5 && (self.is_me(id) || self.contacts.contains_key(id) || self.chat(id).is_some()));
            if let Some(id) = id {
                out.push_str(&self.mention_name(&id));
                rest = &after[digits..];
            } else {
                rest = after;
            }
        }
        out.push_str(rest);
        out
    }

    /// The message on one line without markup, for notifications and lists.
    pub(crate) fn plain(&self, message: &Message) -> String {
        let mentions = self.mentions(&message.mentions);
        let text = match &message.content {
            Content::Text { text, .. } | Content::Interactive { text, .. } => markup::plain(text, &mentions),
            Content::Unsupported { .. } => crate::chats::symbol(&message.content.summary()).1,
            content => self.name_tokens(&markup::plain(&engine::more::preview(content).0, &mentions)),
        };
        crate::text::one_line(&text)
    }

    /// Our own number as people write it.
    pub(crate) fn phone(&self) -> Option<String> {
        self.me.as_deref().and_then(phone_of).map(engine::util::phone)
    }

    /// Our own picture and its version, for the list of accounts.
    pub(crate) fn own_picture(&mut self) -> Option<(PathBuf, u32)> {
        let me = self.me.clone()?;
        if !self.avatars.contains_key(&me) {
            self.want_picture(&me);
        }
        let path = self.avatars.get(&me)?.clone()?;
        Some((path, self.avatar_versions.get(&me).copied().unwrap_or_default()))
    }

    /// The window shows a person or chat for the first time and wants the picture. The file from last time is shown
    /// at once, the engine meanwhile looks for a newer one.
    pub(crate) fn want_picture(&mut self, id: &str) {
        if !self.avatars.contains_key(id) {
            let file = self.dirs.avatar_file(id, false);
            let known = file.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(file);
            self.avatars.insert(id.to_owned(), known);
            self.send(engine::backend::Command::FetchAvatar { id: id.to_owned(), full: false, force: false });
        }
        self.tell_picture(id);
    }

    /// The same for the picture in its full size, which only a few places are large enough for.
    pub(crate) fn want_large_picture(&mut self, id: &str) {
        if !self.large_avatars.contains_key(id) {
            let file = self.dirs.avatar_file(id, true);
            let known = file.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(file);
            self.large_avatars.insert(id.to_owned(), (known, 0));
            self.send(engine::backend::Command::FetchAvatar { id: id.to_owned(), full: true, force: false });
        }
        self.tell_large_picture(id);
    }

    pub(crate) fn large_picture_came(&mut self, id: &str, path: Option<PathBuf>, changed: bool) {
        // Nobody looks at it
        let Some((known, version)) = self.large_avatars.get_mut(id) else { return };
        if changed || *known != path {
            *known = path;
            *version += 1;
            self.tell_large_picture(id);
        }
    }

    fn tell_large_picture(&mut self, id: &str) {
        if let Some((path, version)) = self.large_avatars.get(id)
            && (path.is_some() || *version > 0)
        {
            let view = serde_json::json!({ "id": id, "path": path, "version": version });
            self.tell_every_pane("picture_large", &view);
        }
    }

    pub(crate) fn tell_picture(&mut self, id: &str) {
        if let Some(Some(path)) = self.avatars.get(id) {
            let version = self.avatar_versions.get(id).copied().unwrap_or_default();
            let view = serde_json::json!({ "id": id, "path": path, "version": version });
            self.tell_every_pane("picture", &view);
        }
    }
}
