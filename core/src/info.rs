//! Everything beside the two big lists: the header of the open chat, the drawer with details, people's status, the
//! account and its settings.

use std::collections::{BTreeMap, HashSet};

use engine::backend::LinkStatus;
use engine::model::{Chat, Content, Message, phone_of};
use engine::privacy::PrivacyKind;
use engine::util;
use jiff::civil::Weekday;
use serde_json::{Value, json};

use crate::app::App;
use crate::dates::past_in_sentence;
use crate::language::{counted, locale, say, tr};
use crate::names::colour;
use crate::numbers::size;
use crate::output::Line;
use crate::pictures;
use crate::text::{one_line, seen, styled};
use crate::timeline::{short_number, voters};

fn qr(text: &str) -> Value {
    let Ok(code) = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::M) else {
        return Value::Null;
    };
    let bits: String =
        code.to_colors().iter().map(|colour| if *colour == qrcode::Color::Dark { '1' } else { '0' }).collect();
    json!({ "size": code.width(), "bits": bits })
}

impl App {
    /// The call and what it can use, also while another account is shown.
    pub(crate) fn tell_call(&mut self) {
        let call = self.call_view();
        self.out.set("call", &call);
        let devices = json!({
            "microphones": self.devices.microphones.iter().map(|d| json!({ "id": d.id, "name": d.label })).collect::<Vec<_>>(),
            "speakers": self.devices.speakers.iter().map(|d| json!({ "id": d.id, "name": d.label })).collect::<Vec<_>>(),
            "cameras": self.devices.cameras.iter().map(|d| json!({ "id": d.id, "name": d.label })).collect::<Vec<_>>(),
        });
        self.out.set("devices", &devices);
    }

    pub(crate) fn tell_side(&mut self) {
        let link = self.link_view();
        self.out.set("link", &link);
        let phone = self.me.as_deref().and_then(phone_of);
        let me = json!({
            "id": self.me, "name": self.me_name, "about": crate::text::seen(self.me_about.as_deref().unwrap_or_default()), "phone": phone.map(util::phone),
            // Opens a chat with us on the phone that scans it
            "qr": phone.map(|phone| qr(&format!("https://wa.me/{phone}"))),
        });
        self.out.set("me", &me);
        let mut settings = serde_json::to_value(&self.settings).unwrap_or_default();
        // The window only needs to know that there is a code
        for key in ["app_lock", "chat_lock"] {
            settings[key] = json!(settings[key].as_str().is_some_and(|code| !code.is_empty()));
        }
        self.out.set("settings", &settings);
        let header = self.header();
        self.out.set("chat", &header);
        let info = self.info_view();
        self.out.set("info", &info);
        let votes = self.votes_view();
        self.out.set("votes", &votes);

        let found = self.chat_search_rows();
        let of = self.chat_search.clone();
        self.out.list("found", &of, found);
        let starred = self.starred_rows();
        let of = self.keep.kind.clone();
        self.out.list("starred", &of, starred);
        let of = self.starred_in.clone().unwrap_or_default();
        let starred = self.chat_starred_rows();
        self.out.list("chat_starred", &of, starred);
        let calls = self.call_rows();
        self.out.list("calls", "", calls);

        let statuses = self.status_view();
        self.out.set("statuses", &statuses);
        let communities = self.communities_view();
        self.out.set("communities", &communities);
        self.tell_call();
        let voice = self.voice_view();
        self.out.set("voice", &voice);
        let speech = self.speech_view();
        self.out.set("speech", &speech);

        let invite = self.invite.as_ref().map(|invite| {
            json!({
                "code": invite.code, "error": invite.error, "joining": invite.joining,
                "id": invite.found.as_ref().map(|found| &found.id),
                "title": invite.found.as_ref().map(|found| &found.subject),
                "text": invite.found.as_ref().and_then(|found| found.description.as_ref()),
                "members": invite.found.as_ref().map(|found| found.members),
                "approval": invite.found.as_ref().is_some_and(|found| found.approval),
                "member": invite.found.as_ref().is_some_and(|found| {
                    self.chat(&found.id).is_some_and(|chat| !chat.left && chat.lists_any(&self.our_ids()))
                }),
            })
        });
        self.out.set("invite", &invite);
        let preview = self.preview.as_ref().and_then(|(url, page)| {
            let page = page.as_ref()?;
            Some(json!({
                "url": url,
                "title": page.preview.title,
                "text": page.preview.description,
                "host": url.split("://").nth(1).and_then(|rest| rest.split('/').next()),
                "thumbnail": page.thumbnail.as_ref().map(|bytes| pictures::keep(&format!("composer {url}"), bytes)),
            }))
        });
        self.out.set("preview", &preview);
        let uploads: Vec<Value> = self
            .uploads
            .iter()
            .map(|upload| {
                json!({ "id": upload.id, "chat": upload.chat, "name": upload.name, "percent": upload.percent })
            })
            .collect();
        self.out.set("uploads", &uploads);
        self.out.set("stickers", &self.stickers_view());
        let gifs = json!({
            "waiting": self.gifs.waiting, "error": self.gifs.error, "more": self.gifs.next.is_some(),
            "included": engine::settings::klipy_key("").is_some(),
            "found": self.gifs.found.iter().map(|gif| {
                json!({ "id": gif.id, "still": gif.still, "animated": gif.animated, "width": gif.width, "height": gif.height })
            }).collect::<Vec<_>>(),
        });
        self.out.set("gifs", &gifs);
        let privacy: Vec<Value> = PrivacyKind::ALL
            .into_iter()
            .map(|kind| {
                json!({
                    "exceptions": kind.has_exceptions(),
                    "kind": kind.wire_name(),
                    "label": kind.label(locale()),
                    "value": self.privacy.get(kind).map(|choice| choice.label(locale())),
                    "chosen": self.privacy.get(kind).map(|choice| format!("{choice:?}")),
                    "saving": self.privacy.pending(kind),
                    "choices": kind.choices().iter().map(|choice| {
                        json!({ "key": format!("{choice:?}"), "label": choice.label(locale()) })
                    }).collect::<Vec<_>>(),
                })
            })
            .collect();
        let blocked: Vec<Value> = self
            .blocklist
            .ids
            .iter()
            .flatten()
            .map(|id| json!({ "id": id, "name": self.person(id, None) }))
            .collect();
        self.out.set(
            "privacy",
            &json!({ "loaded": self.privacy.loaded, "editable": self.privacy.editable(), "rows": privacy, "blocked": blocked }),
        );
        let storage = self.storage.map(|storage| {
            json!([
                { "label": tr("Photos"), "files": storage.images, "size": size(storage.image_bytes) },
                { "label": tr("Videos"), "files": storage.videos, "size": size(storage.video_bytes) },
                { "label": tr("Stickers"), "files": storage.stickers, "size": size(storage.sticker_bytes) },
                { "label": tr("Other files"), "files": storage.other, "size": size(storage.other_bytes) },
                { "label": tr("Total"), "files": storage.files_total(), "size": size(storage.bytes_total()) },
            ])
        });
        self.out.set("storage", &storage);
        let more = self.more_view();
        self.out.set("more", &more);
        let keep = self.keep_view();
        self.out.set("keep", &keep);
    }

    fn link_view(&self) -> Value {
        let mut view = json!({
            "linked": self.linked && !matches!(self.link, LinkStatus::Unlinked { .. } | LinkStatus::LoggedOut),
            "syncing": self.syncing, "percent": self.sync_percent, "chats": self.chats.len(),
        });
        let state = match &self.link {
            LinkStatus::Starting => "starting",
            LinkStatus::Unlinked { qr: code, pair_code, pairing_phone } => {
                view["qr"] = code.as_deref().map(qr).unwrap_or_default();
                view["code"] = json!(pair_code);
                view["phone"] = json!(pairing_phone.as_deref().map(util::phone));
                "unlinked"
            }
            LinkStatus::Connecting => "connecting",
            LinkStatus::Connected => "connected",
            LinkStatus::Disconnected { reason } => {
                view["reason"] = json!(reason);
                "disconnected"
            }
            LinkStatus::LoggedOut => "unlinked",
            // Without its key the archive stays closed, so there is nothing to show in the window
            LinkStatus::KeyLost(error) => {
                view["reason"] = json!(error);
                view["linked"] = json!(false);
                "key_missing"
            }
            LinkStatus::Failed(error) if error.contains("keyring") => {
                view["reason"] = json!(error);
                view["linked"] = json!(false);
                "locked"
            }
            LinkStatus::Failed(error) => {
                view["reason"] = json!(error);
                "failed"
            }
        };
        view["state"] = json!(state);
        view
    }

    /// "online", "last seen today at 14:05", members of a group.
    fn subtitle(&self, chat: &Chat) -> String {
        let activity = self.activity(chat, false);
        if !activity.is_empty() {
            return activity;
        }
        if chat.is_channel() {
            return match self.more.channels.get(&chat.id).and_then(|channel| channel["followers"].as_u64()) {
                Some(count) if count < 1000 => counted(count, "1 follower", "{n} followers"),
                Some(count) => say!("{number} followers", number = short_number(count)),
                None => tr("Channel").into(),
            };
        }
        if chat.is_group() {
            return self.members_line(chat);
        }
        if self.is_me(&chat.id) {
            return tr("Message yourself").into();
        }
        match self.presence.get(&chat.id) {
            Some(presence) if presence.online => tr("online").into(),
            Some(presence) => presence.last_seen.map(|time| util::last_seen(locale(), time)).unwrap_or_default(),
            None => String::new(),
        }
    }

    fn unknown(&self, id: &str) -> bool {
        !self.is_me(id) && self.contacts.get(id).is_none_or(|contact| contact.full_name.is_none())
    }

    /// What to know before writing to somebody we have not saved, or to a group such a person put us into.
    fn warning(&self, chat: &Chat) -> Value {
        if chat.is_group() {
            let wrote = self
                .conversations
                .get(&chat.id)
                .is_some_and(|known| known.messages.iter().any(|message| message.from_me));
            let added = self.more.notices.get(&chat.id).into_iter().flatten().rev().find(|notice| {
                notice.kind == "add" && notice.whom.iter().any(|id| self.is_me(id))
            });
            return match added.filter(|notice| !wrote && self.unknown(&notice.who)) {
                Some(notice) => json!({ "name": self.person(&notice.who, None), "phone": phone_of(&notice.who).map(util::phone) }),
                None => Value::Null,
            };
        }
        if chat.is_channel() || engine::model::is_bot(&chat.id) || !self.unknown(&chat.id) {
            return Value::Null;
        }
        let common: Vec<String> = self
            .chats
            .iter()
            .filter(|group| group.is_group() && !group.left && group.participants.contains(&chat.id))
            .map(|group| self.title(group))
            .collect();
        json!({
            "name": self.contacts.get(&chat.id).and_then(|contact| contact.push_name.as_ref()).map(|name| format!("~{name}")),
            "phone": phone_of(&chat.id).map(util::phone),
            "groups": common,
        })
    }

    fn header(&self) -> Value {
        let Some(chat) = self.open_chat.as_deref().and_then(|id| self.chat(id)) else { return Value::Null };
        let blocked = self.blocklist.contains(&chat.id);
        let closed = if blocked {
            "blocked"
        } else if chat.left {
            "left"
        } else if chat.is_channel() {
            if self.runs_channel(&chat.id) { "" } else { "channel" }
        } else if !chat.can_send() {
            "admins"
        } else {
            ""
        };
        let conversation = self.conversations.get(&chat.id);
        let members: Vec<Value> = if chat.is_group() {
            chat.participants
                .iter()
                .filter(|id| !self.is_me(id))
                .map(|id| json!({ "id": id, "name": self.mention_name(id) }))
                .collect()
        } else {
            Vec::new()
        };
        let pins: Vec<Value> = self
            .pins
            .get(&chat.id)
            .into_iter()
            .flatten()
            .map(|pin| json!({ "message": pin.id, "text": one_line(&self.name_tokens(&pin.text)), "me": pin.from_me }))
            .collect();
        json!({
            "warning": self.warning(chat),
            "verified": self.more.channels.get(&chat.id).is_some_and(|channel| channel["verified"] == true),
            "id": chat.id,
            "title": self.title(chat),
            "subtitle": self.subtitle(chat),
            "group": chat.is_group(),
            "channel": chat.is_channel(),
            "runs": self.runs_channel(&chat.id),
            "me": self.is_me(&chat.id),
            "bot": engine::model::is_bot(&chat.id),
            "closed": closed,
            "blocked": blocked,
            "muted": chat.muted(util::now()),
            "archived": chat.archived,
            "pinned": chat.pinned,
            "favorite": chat.favorite,
            "locked": chat.locked,
            "leavable": chat.can_leave(&self.our_ids()),
            "come_back": self.reminder_of_chat(&chat.id),
            "disappearing": chat.disappearing_timer(),
            "stranger": !chat.is_group() && !chat.is_channel() && !self.is_me(&chat.id)
                && self.contacts.get(&chat.id).is_none_or(|contact| contact.full_name.is_none()),
            "members": members,
            "everyone": chat.can_mention_everyone(),
            "pins": pins,
            "loading": conversation.is_some_and(|known| known.loading_older || known.fetching_phone),
            "loaded": conversation.is_some_and(|known| !known.messages.is_empty() || known.complete),
            "complete": conversation.is_some_and(|known| known.complete && known.phone_exhausted),
            "peeking": self.keep.peeking,
            "untold": chat.untold,
            "waits": self.waits(chat),
        })
    }

    fn info_view(&self) -> Value {
        let Some(info) = &self.info else { return Value::Null };
        let empty = Chat::new(info.chat.clone(), String::new());
        let chat = self.chat(&info.chat).unwrap_or(&empty);
        let settings = chat.group_settings.as_ref();
        let mut members: Vec<Value> = Vec::new();
        let tags = self.more.tags.get(&info.chat);
        let tag = |id: &str| tags.map(|tags| tags[id].clone()).unwrap_or_default();
        if chat.is_group() {
            let mut ids: Vec<&String> = chat.participants.iter().collect();
            ids.sort_by_cached_key(|id| {
                (!self.is_me(id), !chat.is_group_admin(id), self.person(id, None).trim_start_matches('~').to_lowercase())
            });
            ids.dedup();
            let ours = self.our_ids();
            for id in ids {
                let me = self.is_me(id);
                members.push(json!({
                    "id": id,
                    "name": self.person(id, None),
                    "text": if me { crate::text::seen(self.me_about.as_deref().unwrap_or_default()).to_owned() } else {
                        phone_of(id).map(util::phone).unwrap_or_default()
                    },
                    "me": me,
                    "admin": chat.is_group_admin(id),
                    "tag": tag(id),
                    "changes": engine::group_admin::member_changes(chat, id, &ours).iter().map(|change| change.kind()).collect::<Vec<_>>(),
                }));
            }
        }
        let common: Vec<Value> = if chat.is_group() || chat.is_channel() {
            Vec::new()
        } else {
            self.chats
                .iter()
                .filter(|group| group.is_group() && !group.left && group.participants.contains(&chat.id))
                .map(|group| json!({ "id": group.id, "name": self.title(group), "text": self.members_line(group) }))
                .collect()
        };
        let shared = info.shared.as_ref();
        let media: Vec<Value> =
            shared.map(|shared| shared.media.iter().map(|message| self.tile(message)).collect()).unwrap_or_default();
        let docs: Vec<Value> =
            shared.map(|shared| shared.docs.iter().map(|message| self.tile(message)).collect()).unwrap_or_default();
        let links: Vec<Value> = shared
            .map(|shared| {
                shared
                    .links
                    .iter()
                    .map(|link| {
                        json!({
                            "message": link.message, "url": link.url, "title": link.title,
                            "time": util::chat_stamp(locale(), link.timestamp),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let now = util::now();
        let details = self.more.people.get(&info.chat);
        let person = details.map(|details| details["person"].clone()).unwrap_or_default();
        let notices = self.more.notices.get(&info.chat);
        let mut past: Vec<Value> = Vec::new();
        for notice in notices.into_iter().flatten().rev().filter(|notice| now - notice.at < 60 * 86_400) {
            let when = util::moment_stamp(locale(), notice.at);
            let text = match notice.kind.as_str() {
                "leave" => say!("Left {when}", when),
                "remove" => say!("Removed {when}", when),
                _ => continue,
            };
            for id in &notice.whom {
                if !chat.participants.contains(id) && !past.iter().any(|known| known["id"] == json!(id)) {
                    past.push(json!({ "id": id, "name": self.person(id, None), "text": text }));
                }
            }
        }
        let created = notices.into_iter().flatten().find(|notice| notice.kind == "create").map(|notice| {
            let day = util::day_key(notice.at).map(|day| util::short_date(locale(), day)).unwrap_or_default();
            match notice.who.as_str() {
                "" => say!("Created on {day}", day),
                who if self.is_me(who) => say!("Created by you on {day}", day),
                who => say!("Created by {who} on {day}", who = self.person(who, None).trim_start_matches('~'), day),
            }
        });
        let requests: Vec<Value> = self
            .more
            .join_requests
            .get(&info.chat)
            .into_iter()
            .flatten()
            .map(|(id, at)| {
                json!({
                    "id": id, "name": self.person(id, None),
                    "text": say!("Asked {when}", when = util::moment_stamp(locale(), *at)),
                })
            })
            .collect();
        let channel = self.more.channels.get(&info.chat).map(|channel| {
            let mut channel = channel.clone();
            channel["count"] = json!(short_number(channel["followers"].as_u64().unwrap_or_default()));
            let role = |role: Option<&str>| match role {
                Some("owner") => tr("Owner"),
                Some("admin") => tr("Admin"),
                _ => "",
            };
            channel["people"] = json!(self.more.followers.get(&info.chat).and_then(Value::as_array).map(|people| {
                let mut people: Vec<Value> = people.iter().map(|person| {
                    let id = person["id"].as_str().unwrap_or_default();
                    json!({
                        "id": id, "name": self.person(id, person["name"].as_str()),
                        "role": person["role"], "badge": role(person["role"].as_str()),
                        "text": person["since"].as_i64().and_then(util::day_key)
                            .map(|day| say!("Follows since {day}", day = util::short_date(locale(), day))),
                    })
                }).collect();
                people.sort_by_key(|person| match person["role"].as_str() {
                    Some("owner") => 0,
                    Some("admin") => 1,
                    _ => 2,
                });
                people
            }));
            channel["insights"] = self.more.insights.get(&info.chat).filter(|known| !known.is_null()).map_or(Value::Null, |known| {
                let reached = known["reached"].as_u64().unwrap_or_default();
                let net = known["net"].as_i64().unwrap_or_default();
                let sign = if net > 0 { "+" } else if net < 0 { "-" } else { "" };
                let days = known["days"].as_array().map(Vec::as_slice).unwrap_or_default();
                let countries = known["countries"].as_array().map(Vec::as_slice).unwrap_or_default();
                json!({
                    "reached": short_number(reached), "net": format!("{sign}{}", short_number(net.unsigned_abs())),
                    "days": days.iter().map(|day| json!({
                        "day": day[0].as_i64().and_then(util::day_key).map(|day| util::short_date(locale(), day)),
                        "follows": day[1], "unfollows": day[2],
                    })).collect::<Vec<_>>(),
                    "countries": countries.iter().map(|country| json!({
                        "code": country[0], "share": country[1].as_f64().unwrap_or_default() / reached.max(1) as f64,
                    })).collect::<Vec<_>>(),
                })
            });
            channel["created"] = json!(channel["created"].as_i64().and_then(util::day_key).map(|day| util::short_date(locale(), day)));
            channel
        });
        let more = json!({
            "about": person["about"].as_str().map(crate::text::seen),
            "username": person["username"],
            "business": details.map(|details| self.business_view(&details["business"])),
            "past": past,
            "created": created,
            "requests": requests,
            "myTag": self.our_ids().into_iter().map(tag).find(|tag| !tag.is_null()),
            "private": settings.is_some_and(|settings| settings.private),
            "community": chat.parent_group_jid.as_ref()
                .and_then(|id| self.communities.iter().find(|one| one.id == *id)).map(|one| one.name.clone()),
            "channelInfo": channel,
            "lists": chat.labels,
            "locked": chat.locked,
            "stranger": !chat.is_group() && !chat.is_channel() && !self.is_me(&info.chat)
                && self.contacts.get(&info.chat).is_none_or(|contact| contact.full_name.is_none()),
            "firstName": self.contacts.get(&info.chat).and_then(|contact| contact.first_name.clone()),
            "tone": self.settings.tones.get(&info.chat),
            "folder": self.settings.folders.get(&info.chat),
            "voiceSpeed": self.settings.voice_speeds.get(&info.chat),
        });
        let mut view = json!({
            "id": info.chat,
            "title": self.title(chat),
            "group": chat.is_group(),
            "channel": chat.is_channel(),
            "me": self.is_me(&info.chat),
            "phone": phone_of(&info.chat).map(util::phone),
            "name": self.contacts.get(&info.chat).and_then(|contact| contact.full_name.clone()),
            "pushName": self.contacts.get(&info.chat).and_then(|contact| contact.push_name.clone()),
            "description": chat.group_description.as_deref().map(|text| styled(text, &[], true)),
            "descriptionText": chat.group_description,
            "count": chat.participants.len(),
            "members": members,
            "common": common,
            "muted": chat.muted(util::now()),
            "blocked": self.blocklist.contains(&chat.id),
            "favorite": chat.favorite,
            "disappearing": util::disappearing_value(locale(), chat.disappearing_timer().unwrap_or(0)),
            "disappearingSeconds": chat.disappearing_timer().unwrap_or(0),
            "starred": self.stars.get(&chat.id).map_or(0, |stars| stars.len()),
            "canEdit": chat.can_edit_info(),
            "canAdd": chat.can_add_members(),
            "canShare": chat.can_share_invite_link(),
            "admin": chat.can_manage_group(),
            "leavable": chat.can_leave(&self.our_ids()),
            "left": chat.left,
            "permissions": settings.map(|settings| json!({
                "info": chat.info_locked == Some(false), "send": !settings.announce,
                "add": settings.members_add, "approve": settings.approval, "link": settings.members_share_link,
                "history": settings.members_share_history,
            })),
            "inviteLink": info.invite_link,
            "inviteCode": Some(info.invite_link.as_str()).filter(|link| !link.is_empty()).map(qr),
            "loaded": shared.is_some(),
            "media": media,
            "docs": docs,
            "links": links,
        });
        if let (Some(view), Value::Object(more)) = (view.as_object_mut(), more) {
            view.extend(more);
        }
        view
    }

    /// Opening hours in words, and whether it is open now is left to the reader: the shop's clock may be another one.
    fn business_view(&self, business: &Value) -> Value {
        if !business.is_object() {
            return Value::Null;
        }
        let clock = |minutes: &Value| {
            let minutes = minutes.as_i64().unwrap_or_default();
            format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
        };
        const DAYS: [(&str, Weekday); 7] = [
            ("mon", Weekday::Monday),
            ("tue", Weekday::Tuesday),
            ("wed", Weekday::Wednesday),
            ("thu", Weekday::Thursday),
            ("fri", Weekday::Friday),
            ("sat", Weekday::Saturday),
            ("sun", Weekday::Sunday),
        ];
        let given = business["hours"].as_array().cloned().unwrap_or_default();
        let hours: Vec<Value> = DAYS
            .iter()
            .filter(|_| !given.is_empty())
            .map(|(short, day)| {
                let times: Vec<String> = given
                    .iter()
                    .filter(|one| one["day"] == *short)
                    .map(|one| match one["mode"].as_str() {
                        Some("open_24h") => tr("Open 24 hours").into(),
                        Some("appointment_only") => tr("By appointment").into(),
                        _ => format!("{} – {}", clock(&one["open"]), clock(&one["close"])),
                    })
                    .collect();
                let day = util::weekday_name(locale(), *day);
                json!({ "day": day, "text": if times.is_empty() { tr("Closed").into() } else { times.join(", ") } })
            })
            .collect();
        let mut view = business.clone();
        view["hours"] = json!(hours);
        view
    }

    pub(crate) fn tile(&self, message: &Message) -> Value {
        let media = message.content.media();
        let (name, ending) = match &message.content {
            Content::Document { file_name, .. } => {
                let name = engine::safety::plain_file_name(file_name);
                let ending = std::path::Path::new(&name)
                    .extension()
                    .map(|ending| ending.to_string_lossy().to_uppercase())
                    .unwrap_or_default();
                (name, ending)
            }
            _ => Default::default(),
        };
        json!({
            "message": message.id,
            "path": media.and_then(|media| media.path.as_ref()),
            "thumbnail": message.thumbnail.as_ref().map(|bytes| pictures::keep(&message.id, bytes)),
            "video": matches!(message.content, Content::Video { .. }),
            "seconds": match message.content { Content::Video { seconds, .. } => seconds, _ => None },
            "name": name,
            "ending": ending,
            "size": media.map(|media| size(media.size)),
            "time": util::chat_stamp(locale(), message.timestamp),
            "month": util::day_key(message.timestamp).map(|day| util::month_heading(locale(), day)),
        })
    }

    pub(crate) fn tell_receipts(&mut self, message: &Message) {
        let group = self.chat(&message.chat).is_some_and(Chat::is_group);
        let stamp = |time: i64| util::moment_stamp(locale(), time);
        let ticks = self.ticks(&message.chat, message.status);
        let mut view = json!({
            "message": message.id, "group": group, "status": ticks,
            "read": message.read_at.filter(|_| ticks == "read").map(stamp), "delivered": message.delivered_at.map(stamp),
            "voice": matches!(message.content, Content::Audio { voice_note: true, .. }),
        });
        if let Some(receipts) = self.receipts.as_ref().filter(|receipts| group && receipts.message == message.id) {
            let rows = |people: Vec<&engine::model::Recipient>, time: fn(&engine::model::Recipient) -> Option<i64>| {
                people
                    .into_iter()
                    .map(|person| {
                        json!({ "id": person.id, "name": self.person(&person.id, None), "time": time(person).map(stamp) })
                    })
                    .collect::<Vec<_>>()
            };
            view["played"] = json!(rows(receipts.played(), |person| person.played_at));
            view["readBy"] = json!(rows(receipts.read(), |person| person.read_at));
            view["deliveredTo"] = json!(rows(receipts.delivered(), |person| person.delivered_at));
            view["remaining"] = json!(receipts.remaining());
        }
        self.out.event("receipts", view);
    }

    /// The poll the drawer shows, with everybody who voted.
    fn votes_view(&self) -> Option<Value> {
        let message = self.find(self.votes_of.as_deref()?)?;
        let Content::Poll { state, .. } = &message.content else { return None };
        let chat = self.chat(&message.chat)?;
        let mut view = self.message_row(chat, message, chat.is_group()).extra;
        let hidden = state.hide_voter_names || view["hidden"] == true;
        let options = view["options"].as_array_mut()?;
        let answered = options.iter().any(|option| option["mine"] == true);
        for (index, option) in options.iter_mut().enumerate() {
            let people: Vec<Value> = voters(state, index)
                .into_iter()
                .filter(|_| !hidden)
                .map(|vote| {
                    json!({
                        "id": vote.id, "time": util::moment_stamp(locale(), vote.timestamp),
                        "name": if vote.from_me { tr("You").into() } else { self.person(&vote.id, Some(&vote.name)) },
                    })
                })
                .collect();
            option["people"] = json!(people);
        }
        // Nobody learns the right answer of a quiz before their own
        if (answered || view["over"] == true)
            && let Some(right) = view["correct"].as_u64()
            && let Some(option) = view["options"].get_mut(right as usize)
        {
            option["correct"] = json!(true);
        }
        let members = chat.participants.iter().collect::<HashSet<_>>().len();
        view["message"] = json!(message.id);
        view["hidden"] = json!(hidden);
        // Those who left the group are among the voters, but no longer among the members
        view["members"] = json!(Some(members).filter(|members| chat.is_group() && *members >= state.voters.max(2)));
        Some(view)
    }

    /// The same in short, for the pictures beside a message under the pointer. Who listened to it has read it too.
    pub(crate) fn tell_readers(&mut self, receipts: &engine::model::MessageReceipts) {
        // Nobody reads more names than that
        const MOST: usize = 40;
        let mut read: Vec<_> = receipts.played().into_iter().chain(receipts.read()).collect();
        read.sort_by_key(|person| std::cmp::Reverse(person.read_at.max(person.played_at)));
        let delivered = receipts.delivered();
        let rows = |people: &[&engine::model::Recipient]| {
            people
                .iter()
                .take(MOST)
                .map(|person| {
                    let time = person.read_at.max(person.played_at).or(person.delivered_at);
                    let time = time.map(|time| util::moment_stamp(locale(), time));
                    json!({ "id": person.id, "name": self.person(&person.id, None), "time": time })
                })
                .collect::<Vec<_>>()
        };
        let view = json!({
            "message": receipts.message, "remaining": receipts.remaining(),
            "read": rows(&read), "readCount": read.len(),
            "delivered": rows(&delivered), "deliveredCount": delivered.len(),
        });
        self.out.event("readers", view);
    }

    pub(crate) fn unseen_statuses(&self) -> usize {
        let now = util::now();
        self.statuses
            .iter()
            .filter(|status| !status.viewed && !status.from_me && status.is_live(now))
            .filter(|status| !self.more.muted_status.contains(&status.sender))
            .count()
    }

    /// Everybody's updates of the last day: our own first, then the unseen ones.
    fn status_view(&self) -> Value {
        let now = util::now();
        let mut people: BTreeMap<&str, Vec<&engine::model::StatusUpdate>> = BTreeMap::new();
        for status in self.statuses.iter().filter(|status| status.is_live(now)) {
            people.entry(if status.from_me { "me" } else { status.sender.as_str() }).or_default().push(status);
        }
        let mut people: Vec<_> = people.into_iter().collect();
        for (_, updates) in &mut people {
            updates.sort_by_key(|status| status.timestamp);
        }
        people.sort_by_key(|(id, updates)| {
            let seen = updates.iter().all(|status| status.viewed);
            (*id != "me", seen, std::cmp::Reverse(updates.last().map_or(0, |status| status.timestamp)))
        });
        let rows: Vec<Value> = people
            .into_iter()
            .map(|(id, updates)| {
                let items: Vec<Value> = updates.iter().map(|status| self.status_item(status)).collect();
                let mine = id == "me";
                json!({
                    "id": if mine { self.me.clone().unwrap_or_default() } else { id.to_owned() },
                    "me": mine,
                    "name": if mine { tr("My status").into() } else {
                        self.person(id, updates.last().and_then(|status| status.sender_name.as_deref()))
                    },
                    "time": updates.last().map(|status| util::moment_stamp(locale(), status.timestamp)),
                    "muted": self.more.muted_status.contains(id),
                    "seen": updates.iter().filter(|status| status.viewed || mine).count(),
                    "items": items,
                })
            })
            .collect();
        json!(rows)
    }

    fn status_item(&self, status: &engine::model::StatusUpdate) -> Value {
        let (kind, text) = match &status.content {
            Content::Text { text, .. } if !text.trim().is_empty() => ("text", text.as_str()),
            Content::Image { caption, .. } => ("image", caption.as_deref().unwrap_or_default()),
            Content::Video { caption, .. } => ("video", caption.as_deref().unwrap_or_default()),
            Content::Audio { .. } => ("audio", ""),
            _ => ("other", tr("This status update can only be opened on your phone")),
        };
        let seconds = match status.content {
            Content::Video { seconds, .. } | Content::Audio { seconds, .. } => seconds,
            _ => None,
        };
        json!({
            "id": status.id, "kind": kind, "text": styled(text, &[], true), "seconds": seconds,
            // A file can be gone, for example when somebody emptied the cache. Then it is downloaded again
            "path": status.content.media().and_then(|media| media.path.as_ref()).filter(|path| path.exists()),
            "failed": status.download_failed, "viewed": status.viewed,
            "details": self.more.status_details.get(&status.id),
            "background": status.background.map(|colour| format!("#{:06x}", colour & 0xff_ffff)),
            "time": util::moment_stamp(locale(), status.timestamp),
        })
    }

    fn communities_view(&self) -> Value {
        let mut communities: Vec<_> = self
            .communities
            .iter()
            .map(|community| {
                // The announcements first, then the groups we are in as the chats are sorted, then the others by name
                let mut groups: Vec<_> = community
                    .subgroups
                    .iter()
                    .filter(|group| !group.is_hidden_group)
                    .map(|group| (group, self.chat(&group.id).filter(|chat| !chat.left)))
                    .collect();
                groups.sort_by_cached_key(|(group, chat)| {
                    let latest = chat.map_or(0, |chat| chat.last_activity);
                    (!group.is_default_sub_group, chat.is_none(), std::cmp::Reverse(latest), group.name.to_lowercase())
                });
                let latest = groups.iter().filter_map(|(_, chat)| *chat).map(|chat| chat.last_activity).max();
                (std::cmp::Reverse(latest), community, groups)
            })
            .collect();
        communities.sort_by_cached_key(|(latest, community, _)| (*latest, community.name.to_lowercase()));
        let now = util::now();
        let rows = communities.into_iter().map(|(_, community, groups)| {
            // Admins of the announcements are the admins of the community
            let admin = community.announcements().and_then(|group| self.chat(&group.id)).is_some_and(|chat| chat.admin);
            let groups: Vec<Value> = groups
                .into_iter()
                .map(|(group, chat)| {
                    let name = if group.is_default_sub_group { tr("Announcements") } else { group.name.as_str() };
                    json!({
                        "id": group.id, "name": name, "announcements": group.is_default_sub_group,
                        "member": chat.is_some(), "members": group.participant_count,
                        "row": chat.map(|chat| self.chat_row(chat, now)),
                    })
                })
                .collect();
            json!({
                "id": community.id, "name": community.name, "groups": groups, "admin": admin,
                "text": engine::markup::plain(seen(community.description.as_deref().unwrap_or_default()), &[]),
                "members": community.participant_count,
            })
        });
        rows.collect()
    }

    pub(crate) fn missed_calls(&self) -> usize {
        self.call_log
            .iter()
            .filter(|entry| entry.timestamp > self.calls_seen && !entry.from_me)
            .filter(|entry| {
                use engine::model::CallStatus::{ConnectionLost, Missed, NoAnswer};
                matches!(entry.content, Content::Call { status: Missed | NoAnswer | ConnectionLost, .. })
            })
            .count()
    }

    /// The calls page. Calls with the same person one after the other share a row.
    fn call_rows(&self) -> Vec<Line> {
        struct Entry {
            key: String,
            chat: String,
            view: Value,
            count: usize,
            incoming: bool,
            time: i64,
            messages: Vec<String>,
        }
        let (words, only_missed) = &self.more.calls_with;
        let hidden: HashSet<&str> = self.settings.calls_hidden.iter().map(String::as_str).collect();
        let cleared = self.settings.calls_cleared.get(&self.out.account).copied().unwrap_or_default();
        let mut entries: Vec<Entry> = Vec::new();
        for message in &self.call_log {
            let Content::Call { video, status, duration, group, participants } = message.content else { continue };
            if self.chat(&message.chat).is_some_and(|chat| chat.locked)
                || message.timestamp <= cleared
                || hidden.contains(message.id.as_str())
                || !self.title_of(&message.chat).to_lowercase().contains(words.as_str())
            {
                continue;
            }
            let view = self.call_entry(message.from_me, video, status, duration, group, participants);
            if *only_missed && view["missed"] != true {
                continue;
            }
            if let Some(last) = entries.last_mut()
                && last.chat == message.chat
                && last.incoming == !message.from_me
                && last.view["missed"] == view["missed"]
                && last.view["video"] == view["video"]
                && util::day_key(last.time) == util::day_key(message.timestamp)
            {
                last.count += 1;
                last.messages.push(message.id.clone());
                continue;
            }
            entries.push(Entry {
                key: message.id.clone(),
                chat: message.chat.clone(),
                view,
                count: 1,
                incoming: !message.from_me,
                time: message.timestamp,
                messages: vec![message.id.clone()],
            });
        }
        let mut rows = Vec::new();
        if words.is_empty() && !only_missed {
            let mut favorites: Vec<_> =
                self.chats.iter().filter(|chat| chat.favorite && !chat.is_channel() && !chat.locked && !chat.left).collect();
            favorites.sort_by_key(|chat| chat.favorite_position);
            if !favorites.is_empty() {
                rows.push(Line::new("favorites", &json!({ "kind": "heading", "title": tr("Favorites") })));
                rows.extend(favorites.iter().map(|chat| {
                    let row = json!({
                        "kind": "favorite", "id": chat.id, "title": self.title(chat), "group": chat.is_group(),
                        "colour": colour(&chat.id),
                    });
                    Line::new(format!("favorite {}", chat.id), &row)
                }));
                if !entries.is_empty() {
                    rows.push(Line::new("recent", &json!({ "kind": "heading", "title": tr("Recent") })));
                }
            }
        }
        rows.extend(entries
            .iter()
            .map(|entry| {
                let missed = entry.view["missed"].as_bool().unwrap_or_default();
                let direction = match (entry.incoming, missed) {
                    (_, true) => tr("Missed"),
                    (true, _) => tr("Incoming"),
                    (false, _) => tr("Outgoing"),
                };
                let row = json!({
                    "kind": "call", "id": entry.chat, "title": self.title_of(&entry.chat), "group": entry.view["group"],
                    "count": entry.count, "text": direction, "detail": entry.view["text"],
                    "time": past_in_sentence(entry.time), "video": entry.view["video"],
                    "missed": missed, "incoming": entry.incoming, "colour": colour(&entry.chat),
                    "messages": entry.messages,
                });
                Line::new(entry.key.clone(), &row)
            }));
        rows
    }
}
