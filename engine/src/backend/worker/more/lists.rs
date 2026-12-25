//! Lists of chats as WhatsApp keeps them: made here or on the phone, the same on every device. And clearing a chat
//! without its starred messages.

use super::*;
use whatsapp_rust::{ChatLabel, ClearChatOptions, MediaDeletion, StarredMessages};

/// `LabelEditAction.ListType.CUSTOM`: a list somebody made, not one of WhatsApp's own
const CUSTOM: i32 = 5;

impl Worker {
    /// Adds a list or changes its name and members. The phone and other devices get it as soon as we are online.
    pub(super) fn save_list(&mut self, id: String, name: &str, chats: &[ChatId]) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let id = if id.is_empty() { self.archive.next_list().unwrap_or_default() } else { id };
        let before = self.archive.list_members(&id).unwrap_or_default();
        if let Err(error) = self.archive.put_list(&id, &name, None) {
            return self.sorry("Could not save the list", error);
        }
        let mut changed = Vec::new();
        for chat in before.iter().filter(|chat| !chats.contains(chat)) {
            changed.push((chat.clone(), false));
        }
        for chat in chats.iter().filter(|chat| !before.contains(chat)) {
            changed.push((chat.clone(), true));
        }
        for (chat, on) in &changed {
            let _ = self.archive.put_in_list(&id, chat, *on);
            self.emit_chat(chat);
        }
        self.emit_labels();
        self.list_to_phone(id, changed);
    }

    /// Writes a list and changes of its members to WhatsApp.
    fn list_to_phone(&self, id: String, changed: Vec<(ChatId, bool)>) {
        let Some(client) = self.connected_client() else { return };
        let labels = self.archive.labels().unwrap_or_default();
        let Some((order, label)) = labels.iter().enumerate().find(|(_, label)| label.id == id) else { return };
        let mut wanted = ChatLabel::new(id.clone(), label.name.clone());
        wanted.order_index = Some(order as i32);
        wanted.is_active = Some(true);
        wanted.list_type = Some(CUSTOM);
        self.in_background("Could not send the list to your phone", async move {
            let labels = client.labels().guard()?;
            labels.write_label(&wanted).await?;
            for (chat, on) in changed {
                let Some(jid) = Self::jid_of(&chat) else { continue };
                if on {
                    labels.add_chat_label(&id, &jid).await?;
                } else {
                    labels.remove_chat_label(&id, &jid).await?;
                }
            }
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }

    pub(super) fn delete_list(&mut self, id: String) {
        let members = self.archive.list_members(&id).unwrap_or_default();
        let _ = self.archive.delete_label(&id);
        for chat in members {
            self.emit_chat(&chat);
        }
        self.emit_labels();
        let Some(client) = self.connected_client() else { return };
        self.in_background("Could not delete the list on your phone", async move {
            client.labels().guard()?.delete_label(&id).await?;
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }

    pub(super) fn order_lists(&mut self, ids: &[String]) {
        let labels = self.archive.labels().unwrap_or_default();
        for (order, id) in ids.iter().enumerate() {
            if let Some(label) = labels.iter().find(|label| label.id == *id) {
                let _ = self.archive.put_list(id, &label.name, Some(order as i64));
            }
        }
        self.emit_labels();
        for id in ids {
            self.list_to_phone(id.clone(), Vec::new());
        }
    }

    pub(super) fn put_in_list(&mut self, id: String, chat: ChatId, on: bool) {
        if self.archive.put_in_list(&id, &chat, on).unwrap_or(false) {
            self.emit_chat(&chat);
            self.list_to_phone(id, vec![(chat, on)]);
        }
    }

    /// A list was changed on another device.
    pub(super) fn list_event(&mut self, event: &wa_events::Event) {
        match event {
            wa_events::Event::LabelEditUpdate(update) => {
                let action = &update.action;
                // Unread, favourites and groups are lists of WhatsApp's own and are always there
                if action.r#type.is_some_and(|kind| kind as i32 != CUSTOM) {
                    return;
                }
                if action.deleted == Some(true) || action.is_active == Some(false) {
                    let _ = self.archive.delete_label(&update.label_id);
                } else if let Some(name) = action.name.as_deref().filter(|name| !name.trim().is_empty()) {
                    let order = action.order_index.map(i64::from);
                    let _ = self.archive.put_list(&update.label_id, name, order);
                }
                self.emit_labels();
            }
            wa_events::Event::LabelAssociationUpdate(update) => {
                let chat = self.canonical(&update.chat_jid);
                let on = update.action.labeled.unwrap_or(false);
                if self.archive.put_in_list(&update.label_id, &chat, on).unwrap_or(false) {
                    self.emit_chat(&chat);
                }
            }
            _ => {}
        }
    }

    /// Empties a chat here and on the phone, except for what is starred.
    pub(super) fn clear_chat_keeping(&mut self, chat: ChatId) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let Some(through) = clear_boundary(self.archive.messages(&chat, None, 1)) else {
            return self.sorry("Could not clear the chat", "Its messages could not be read");
        };
        let voice = self.voice();
        self.in_background("Could not clear the chat", async move {
            let options = ClearChatOptions::default()
                .with_starred_messages(StarredMessages::Keep)
                .with_media(MediaDeletion::Delete);
            let range = whatsapp_rust::message_range(through, None, Vec::new());
            client.chat_actions().clear_chat_with_options(&jid, options, Some(range)).await?;
            voice.ask(Ask::ClearedKeeping { chat, through });
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }

    pub(super) fn cleared_keeping(&mut self, chat: &str, through: i64) {
        let media = match self.archive.clear_unstarred(chat, through) {
            Ok(media) => media,
            Err(error) => return self.sorry("Could not clear the chat", error),
        };
        self.drop_cached_media(&media);
        self.emit(Event::ChatCleared { chat: chat.to_owned(), through });
        self.load_chat(chat.to_owned(), None);
        self.emit_chat(chat);
        self.emit(Event::ChatSharedChanged(chat.to_owned()));
    }
}
