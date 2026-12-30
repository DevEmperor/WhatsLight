//! Contacts beyond their name, and the account's own settings at WhatsApp.

use serde_json::json;

use super::*;
use crate::i18n::{Locale, fill, gettext, ngettext};
use whatsapp_rust::types::events::TempBanReason;
use whatsapp_rust::{SecurityCodeVersion, TextStatusExpiry, UsernameLookup};

/// The passkey lies in the phone, and only a browser with Bluetooth can ask it for an answer. Without these words the
/// page with the QR code would just stay.
pub(in crate::backend::worker) fn passkey_wanted(locale: Locale) -> String {
    gettext(
        locale,
        "WhatsApp asks for the passkey of your account, which WhatsLight cannot use. Remove the passkey on your phone \
         under Settings, Account, Passkeys, link this computer, and create the passkey again afterwards.",
    )
    .into_owned()
}

/// When WhatsApp stops accepting this version of its web client, as far as it has said so.
fn expires(client: &Client) -> Option<i64> {
    let device = client.persistence_manager().get_device_snapshot();
    let version = (device.app_version_primary, device.app_version_secondary, device.app_version_tertiary);
    device.server_client_expiration.as_ref().filter(|known| known.version == version).map(|known| known.expires_at)
}

/// Why and for how long WhatsApp keeps the account out.
pub(in crate::backend::worker) fn ban_text(locale: Locale, code: &TempBanReason, time: std::time::Duration) -> String {
    let hours = u32::try_from(time.as_secs().div_ceil(3600)).unwrap_or(u32::MAX).max(1);
    let (time, count) = if hours < 48 {
        (ngettext(locale, "{n} hour", "{n} hours", hours), hours)
    } else {
        (ngettext(locale, "{n} day", "{n} days", hours.div_ceil(24)), hours.div_ceil(24))
    };
    let reason = match code {
        TempBanReason::SentToTooManyPeople => {
            gettext(locale, "You sent too many messages to people who don't have you in their address books")
        }
        TempBanReason::BlockedByUsers => gettext(locale, "Too many people blocked you"),
        TempBanReason::CreatedTooManyGroups => {
            gettext(locale, "You created too many groups with people who don't have you in their address books")
        }
        TempBanReason::SentTooManySameMessage => gettext(locale, "You sent the same message to too many people"),
        TempBanReason::BroadcastList => gettext(locale, "You sent too many messages to a broadcast list"),
        _ => gettext(locale, "WhatsApp did not say why"),
    };
    let time = fill(&time, &[("n", &count.to_string())]);
    fill(
        &gettext(locale, "WhatsApp has blocked your account. {reason}. Time until it is free again: {time}"),
        &[("reason", &reason), ("time", &time)],
    )
}

/// WhatsApp wants an id for the steps from trying a name to saving it.
fn session() -> String {
    let id = u128::from_be_bytes(rand::random()) & !(0xf << 76) & !(0x3 << 62) | (4 << 76) | (2 << 62);
    let id = format!("{id:032x}");
    [&id[..8], &id[8..12], &id[12..16], &id[16..20], &id[20..]].join("-")
}

fn worked(data: Option<serde_json::Value>, part: &str) -> bool {
    data.is_some_and(|data| data[part]["result"] == "SUCCESS")
}

fn username_trouble(locale: Locale, error: &whatsapp_rust::MexError) -> std::borrow::Cow<'static, str> {
    match error {
        whatsapp_rust::MexError::GraphQl { code: 40601, .. } => gettext(locale, "This username is not available"),
        whatsapp_rust::MexError::GraphQl { code: 40602 | 40603 | 403 | 429, .. } => {
            gettext(locale, "You can't make changes to your username right now. Try again later.")
        }
        error => {
            log::warn!("the username was not accepted: {error}");
            gettext(locale, "Something went wrong. Please try again later.")
        }
    }
}

fn username_error(
    locale: Locale,
    answer: Result<bool, whatsapp_rust::MexError>,
) -> Option<std::borrow::Cow<'static, str>> {
    match answer {
        Ok(true) => None,
        Ok(false) => Some(gettext(locale, "We couldn't complete your request")),
        Err(error) => Some(username_trouble(locale, &error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_session_is_a_random_uuid() {
        let id = session();
        assert_eq!(id.split('-').map(str::len).collect::<Vec<_>>(), [8, 4, 4, 4, 12]);
        assert_eq!(&id[14..15], "4");
        assert!("89ab".contains(&id[19..20]));
        assert_ne!(id, session());
    }

    #[test]
    fn only_a_success_counts() {
        assert!(worked(Some(json!({"xwa2_username_set": {"result": "SUCCESS"}})), "xwa2_username_set"));
        assert!(!worked(Some(json!({"xwa2_username_set": {"result": "TAKEN"}})), "xwa2_username_set"));
        assert!(!worked(Some(json!({"xwa2_username_set": null})), "xwa2_username_set"));
        assert!(!worked(None, "xwa2_username_set"));
    }

    #[test]
    fn a_ban_names_its_time_and_its_reason() {
        let text = |seconds| {
            ban_text(Locale::English, &TempBanReason::BlockedByUsers, std::time::Duration::from_secs(seconds))
        };
        assert_eq!(
            text(60),
            "WhatsApp has blocked your account. Too many people blocked you. Time until it is free again: 1 hour"
        );
        assert!(text(3601).ends_with(": 2 hours"));
        assert!(text(3 * 86_400).ends_with(": 3 days"));
    }
}

impl Worker {
    /// The name somebody gave themselves often comes under their privacy id, before their number is known. They are shown
    /// with the number then, so the name has to follow: the id with the number, and the name, if it has none there yet.
    pub(in crate::backend::worker) fn own_name_under(&self, lid: &str, pn: &str) -> Option<(ChatId, String)> {
        let name = |id: &str| self.contacts.get(id)?.push_name.clone().filter(|name| !name.is_empty());
        let id = format!("{pn}@s.whatsapp.net");
        if name(&id).is_some() {
            return None;
        }
        name(&format!("{lid}@lid")).map(|name| (id, name))
    }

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
        let session = self.account_session;
        self.in_background("Could not change your about text", async move {
            let expiry = match seconds {
                0 => TextStatusExpiry::Never,
                seconds => TextStatusExpiry::After(std::time::Duration::from_secs(seconds)),
            };
            let text = text.trim().to_owned();
            let emoji = Some(emoji.trim()).filter(|emoji| !emoji.is_empty());
            client.profile().set_text_status(&text, emoji, expiry).await?;
            let shown = [emoji.unwrap_or_default(), &text].join(" ").trim().to_owned();
            let _ = commands.send(Command::MeInfo { session, about: Some(shown).filter(|about| !about.is_empty()) });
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

    pub(super) fn check_username(&mut self, name: String) {
        let voice = self.voice();
        let Some(client) = self.connected_client() else {
            let error = gettext(voice.locale, "Not connected to WhatsApp");
            return voice.tell(Tell::Event("username_checked", json!({"name": name, "error": error})));
        };
        tokio::spawn(async move {
            let ask = whatsapp_rust::mex_operation!(whatsapp_rust::wacore::iq::mex_operations::username_availability);
            let question = json!({"input": name, "session_id": session(), "source": "USER_INPUT"});
            let answer = client.mex().execute(ask.raw_request(question)).await;
            let checked = match answer {
                Ok(answer) => json!({"name": name, "free": worked(answer.data, "xwa2_username_check")}),
                Err(error) => json!({"name": name, "error": username_trouble(voice.locale, &error)}),
            };
            voice.tell(Tell::Event("username_checked", checked));
        });
    }

    pub(super) fn set_username(&mut self, name: String) {
        let voice = self.voice();
        let Some(client) = self.connected_client() else {
            let error = gettext(voice.locale, "Not connected to WhatsApp");
            return voice.tell(Tell::Event("username_saved", json!({"name": name, "error": error})));
        };
        tokio::spawn(async move {
            use whatsapp_rust::wacore::iq::mex_operations as known;
            let change = async {
                let question = if name.is_empty() {
                    // Without a name there is nothing left the key could belong to
                    let ask = whatsapp_rust::mex_operation!(known::set_username_key);
                    client.mex().execute(ask.raw_request(json!({}))).await?;
                    json!({})
                } else {
                    let own = client.mex().get_username().await?;
                    let reserved = own.and_then(|own| own.state).is_some_and(|state| state == "RESERVED");
                    json!({"input": name, "reserved": reserved, "session_id": session(), "source": "USER_INPUT"})
                };
                let ask = whatsapp_rust::mex_operation!(known::set_username);
                let answer = client.mex().execute(ask.raw_request(question)).await?;
                Ok::<_, whatsapp_rust::MexError>(worked(answer.data, "xwa2_username_set"))
            };
            let error = username_error(voice.locale, change.await);
            voice.tell(Tell::Event("username_saved", json!({"name": name, "error": error})));
            voice.ask(Ask::LoadUsername);
        });
    }

    pub(super) fn set_username_key(&mut self, key: String) {
        let voice = self.voice();
        let Some(client) = self.connected_client() else {
            let error = gettext(voice.locale, "Not connected to WhatsApp");
            return voice.tell(Tell::Event("username_key_saved", json!({"key": key, "error": error})));
        };
        tokio::spawn(async move {
            let ask = whatsapp_rust::mex_operation!(whatsapp_rust::wacore::iq::mex_operations::set_username_key);
            let question = if key.is_empty() { json!({}) } else { json!({"pin": key}) };
            let answer = client.mex().execute(ask.raw_request(question)).await;
            let error = username_error(voice.locale, answer.map(|answer| worked(answer.data, "xwa2_username_pin_set")));
            voice.tell(Tell::Event("username_key_saved", json!({"key": key, "error": error})));
            voice.ask(Ask::LoadUsername);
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
