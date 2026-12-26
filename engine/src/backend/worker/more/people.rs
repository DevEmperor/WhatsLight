//! Contacts beyond their name, and the account's own settings at WhatsApp.

use serde_json::json;

use super::*;
use whatsapp_rust::types::events::TempBanReason;
use whatsapp_rust::{SecurityCodeVersion, TextStatusExpiry, UsernameLookup};

/// The passkey lies in the phone, and only a browser with Bluetooth can ask it for an answer. Without these words the
/// page with the QR code would just stay.
pub(in crate::backend::worker) const PASSKEY_WANTED: &str = "WhatsApp asks for the passkey of your account, which \
    WhatsLight cannot use. Remove the passkey on your phone under Settings, Account, Passkeys, link this computer, and \
    create the passkey again afterwards.";

/// When WhatsApp stops accepting this version of its web client, as far as it has said so.
fn expires(client: &Client) -> Option<i64> {
    let device = client.persistence_manager().get_device_snapshot();
    let version = (device.app_version_primary, device.app_version_secondary, device.app_version_tertiary);
    device.server_client_expiration.as_ref().filter(|known| known.version == version).map(|known| known.expires_at)
}

/// Why and for how long WhatsApp keeps the account out.
pub(in crate::backend::worker) fn ban_text(code: &TempBanReason, time: std::time::Duration) -> String {
    let hours = time.as_secs().div_ceil(3600);
    let time = match hours {
        0 | 1 => "an hour".to_owned(),
        2..48 => format!("{hours} hours"),
        _ => format!("{} days", hours.div_ceil(24)),
    };
    let reason = code.to_string();
    // It starts with the number of the reason
    let reason = reason.split_once(": ").map_or(reason.as_str(), |(_, words)| words);
    format!("WhatsApp has blocked your account for {time} because {reason}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ban_names_its_time_and_its_reason() {
        let text = |seconds| ban_text(&TempBanReason::BlockedByUsers, std::time::Duration::from_secs(seconds));
        assert_eq!(text(60), "WhatsApp has blocked your account for an hour because too many people blocked you");
        assert!(text(3601).contains("for 2 hours because"));
        assert!(text(3 * 86_400).contains("for 3 days because"));
    }
}

impl Worker {
    /// What a contact shares with us, and what a business says about itself.
    pub(super) fn load_person(&mut self, id: ChatId) {
        let Some((client, jid)) = self.line_to(&id) else { return };
        let voice = self.voice();
        tokio::spawn(async move {
            let known = client.contacts().get_user_info(std::slice::from_ref(&jid)).await;
            let person = known.ok().and_then(|people| people.into_values().next());
            let business = if person.as_ref().is_some_and(|person| person.is_business) {
                client.get_business_profile(&jid).await.ok().flatten()
            } else {
                None
            };
            let person = person.map(|person| {
                json!({
                    "about": person.status,
                    "username": person.username.map(|name| name.to_string()),
                    "business": person.is_business,
                })
            });
            let business = business.map(|business| {
                let hours = business.business_hours;
                let days = hours.business_config.unwrap_or_default();
                let days: Vec<_> = days
                    .iter()
                    .map(|day| {
                        json!({
                            "day": day.day_of_week.as_str(),
                            "mode": day.mode.as_str(),
                            "open": day.open_time,
                            "close": day.close_time,
                        })
                    })
                    .collect();
                json!({
                    "text": business.description,
                    "email": business.email,
                    "websites": business.website,
                    "address": business.address,
                    "categories": business.categories.iter().map(|category| category.name.clone()).collect::<Vec<_>>(),
                    "zone": hours.timezone,
                    "hours": days,
                })
            });
            voice.tell(Tell::Event("person", json!({"id": id, "person": person, "business": business})));
        });
    }

    pub(super) fn find_username(&mut self, name: String, key: String) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        let lids = self.lid_to_pn.clone();
        self.in_background("Could not look for the username", async move {
            let name = name.trim().trim_start_matches('@').to_owned();
            let key = Some(key.trim()).filter(|key| !key.is_empty());
            let answer = client.contacts().find_by_username(&name, key).await?;
            let found = match answer {
                UsernameLookup::Found(person) => {
                    let id = person.pn_jid.as_ref().unwrap_or(&person.jid);
                    json!({"username": name, "state": "found", "id": new_group::canonical_jid(id, &lids)})
                }
                UsernameLookup::KeyRequired { .. } => json!({"username": name, "state": "key"}),
                _ => json!({"username": name, "state": "none"}),
            };
            voice.tell(Tell::Event("username_found", found));
            Ok::<_, whatsapp_rust::ContactError>(())
        });
    }

    /// Takes somebody out of the address book, here and on the phone.
    pub(super) fn forget_contact(&mut self, id: ChatId) {
        let Some((client, jid)) = self.line_to(&id) else { return };
        let voice = self.voice();
        self.in_background("Could not delete the contact", async move {
            client.chat_actions().remove_contact(&jid).await?;
            voice.ask(Ask::Forgotten { id });
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }

    pub(super) fn forgotten(&mut self, id: &str) {
        let Some(jid) = Self::jid_of(id) else { return };
        self.on_contact_removed(&jid);
        let _ = self.archive.forget_contact_name(id);
        if let Some(contact) = self.contacts.get_mut(id) {
            contact.full_name = None;
            contact.first_name = None;
        }
        self.emit(Event::Contacts(self.contacts.values().cloned().collect()));
        self.emit_chat(id);
        self.voice().done("Contact deleted");
    }

    /// The sixty digits two people compare to be sure that nobody reads along.
    pub(super) fn load_security_code(&mut self, id: ChatId) {
        let Some((client, jid)) = self.line_to(&id) else { return };
        let voice = self.voice();
        self.in_background("Could not load the security code", async move {
            let version = if jid.is_lid() { SecurityCodeVersion::V4 } else { SecurityCodeVersion::V3 };
            let code = client.signal().security_code(&jid, version).await?;
            voice.tell(Tell::Event("security_code", json!({"id": id, "code": code})));
            Ok::<_, whatsapp_rust::SignalError>(())
        });
    }

    /// How long messages last in new chats.
    pub(super) fn default_timer(&mut self, seconds: u32) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        self.in_background("Could not change the timer", async move {
            client.set_default_disappearing_mode(seconds).await?;
            voice.ask(Ask::DefaultTimerSet { seconds });
            Ok::<_, whatsapp_rust::request::IqError>(())
        });
    }

    pub(super) fn default_timer_set(&mut self, seconds: u32) {
        let _ = self.archive.set_meta("default_ephemeral_expiration", &seconds.to_string());
        let now = crate::util::now().to_string();
        let _ = self.archive.set_meta("default_ephemeral_setting_timestamp", &now);
        self.emit_account_facts();
    }

    /// What the window shows about the account beside its name.
    pub(super) fn emit_account_facts(&self) {
        let timer = self.default_ephemeral_expiration().unwrap_or_default();
        let previews = self.client.as_ref().and_then(|client| client.app_state_settings().link_previews_disabled());
        self.tell(Tell::Event("account", json!({"timer": timer, "no_previews": previews.unwrap_or(false)})));
    }

    /// The short text under our name, with an emoji and an end if wanted.
    pub(super) fn about(&mut self, text: String, emoji: String, seconds: u64) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let commands = self.commands.clone();
        self.in_background("Could not change your about text", async move {
            let expiry = match seconds {
                0 => TextStatusExpiry::Never,
                seconds => TextStatusExpiry::After(std::time::Duration::from_secs(seconds)),
            };
            let text = text.trim().to_owned();
            let emoji = Some(emoji.trim()).filter(|emoji| !emoji.is_empty());
            client.profile().set_text_status(&text, emoji, expiry).await?;
            let shown = [emoji.unwrap_or_default(), &text].join(" ").trim().to_owned();
            let _ = commands.send(Command::MeInfo { about: Some(shown).filter(|about| !about.is_empty()) });
            Ok::<_, whatsapp_rust::ProfileError>(())
        });
    }

    pub(super) fn load_username(&mut self) {
        let Some(client) = self.connected_client() else { return };
        let voice = self.voice();
        tokio::spawn(async move {
            match client.mex().get_username().await {
                Ok(own) => {
                    let own = own.map(|own| json!({"name": own.username, "state": own.state, "key": own.key}));
                    voice.tell(Tell::Event("own_username", own.unwrap_or(serde_json::Value::Null)));
                }
                Err(error) => log::debug!("own username not read: {error}"),
            }
        });
    }

    pub(super) fn link_previews(&mut self, on: bool) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        self.in_background("Could not change the link previews", async move {
            client.app_state_settings().set_link_previews_disabled(!on).await?;
            voice.ask(Ask::LoadAccount);
            Ok::<_, whatsapp_rust::AppStateError>(())
        });
    }

    /// Works before a phone is linked too.
    pub(super) fn try_proxy(&mut self, address: String) {
        let voice = self.voice();
        tokio::spawn(async move {
            let result = match crate::proxy::Proxy::parse(&address) {
                Ok(proxy) => proxy.check().await,
                Err(error) => Err(error),
            };
            voice.tell(Tell::Event("proxy_tried", json!({"address": address, "error": result.err()})));
        });
    }

    /// Whether WhatsApp keeps this account from writing to new people, or this version from connecting.
    pub(in crate::backend::worker) fn load_limits(&mut self) {
        let Some(client) = self.connected_client() else { return };
        let voice = self.voice();
        tokio::spawn(async move {
            let lock = client.mex().fetch_reachout_timelock().await.ok();
            let quota = client.mex().fetch_new_chat_message_capping_info().await.ok();
            let until = lock
                .filter(|lock| lock.is_active == Some(true))
                .map(|lock| lock.time_enforcement_ends.and_then(|end| end.parse::<i64>().ok()).unwrap_or_default());
            let left = quota.as_ref().and_then(|quota| quota.remaining_quota());
            let again = quota.as_ref().and_then(|quota| quota.cycle_end_timestamp);
            let limits = json!({
                "locked_until": until, "new_chats_left": left, "again": again, "expires": expires(&client),
            });
            voice.tell(Tell::Event("limits", limits));
        });
    }
}
