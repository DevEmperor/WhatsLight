//! Groups and communities: who asks to join, tags of members, invitations, old messages for new members.

use super::*;
use crate::more::HistoryAnswer;
use whatsapp_rust::{
    CreateCommunityOptions, GroupDescription, JoinGroupResult, MemberLinkMode, MemberShareHistoryMode,
};

/// As many as WhatsApp sends to somebody new at most.
const SHARED_MESSAGES: usize = 100;
/// WhatsApp shares no older messages than these.
const SHARED_SECONDS: i64 = 14 * 86_400;

impl Worker {
    fn jids(people: &[ChatId]) -> Vec<Jid> {
        people.iter().filter_map(|id| Self::jid_of(id)).collect()
    }

    pub(super) fn load_join_requests(&mut self, chat: ChatId) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        let lids = self.lid_to_pn.clone();
        self.in_background("Could not load the requests", async move {
            let requests = client.groups().get_membership_requests(jid).await?;
            let people = requests
                .iter()
                .map(|request| {
                    (new_group::canonical_jid(&request.jid, &lids), request.request_time.unwrap_or_default() as i64)
                })
                .collect();
            voice.tell(Tell::JoinRequests { chat, people });
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    pub(super) fn answer_join_request(&mut self, chat: ChatId, people: &[ChatId], accept: bool) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let people = Self::jids(people);
        let voice = self.voice();
        self.in_background("Could not answer the request", async move {
            let groups = client.groups();
            if accept {
                groups.approve_membership_requests(jid, &people).await?;
            } else {
                groups.reject_membership_requests(jid, &people).await?;
            }
            voice.ask(Ask::LoadJoinRequests { chat });
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    pub(super) fn member_tag(&mut self, chat: &str, text: String) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        let chat = chat.to_owned();
        self.in_background("Could not change your tag", async move {
            let text = text.trim().to_owned();
            client.groups().update_member_label(jid, text.as_str()).await?;
            voice.ask(Ask::TagHere { chat, text });
            voice.done("Your tag was changed");
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    /// Keeps the tag somebody gave themselves in a group. An empty one takes it away.
    pub(super) fn tag_here(&mut self, chat: &str, person: Option<&str>, text: &str) {
        let person = person.map_or_else(|| self.me(), str::to_owned);
        if let Err(error) = self.archive.put_member_tag(chat, &person, text) {
            log::warn!("could not store a tag: {error}");
        }
        self.emit_tags(chat);
    }

    pub(super) fn emit_tags(&self, chat: &str) {
        let tags: serde_json::Map<String, serde_json::Value> = self
            .archive
            .member_tags(chat)
            .unwrap_or_default()
            .into_iter()
            .map(|(person, tag)| (person, tag.into()))
            .collect();
        self.tell(Tell::Event("tags", serde_json::json!({ "chat": chat, "tags": tags })));
    }

    pub(super) fn member_right(&mut self, chat: ChatId, right: &str, members: bool) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let link = right == "link";
        let commands = self.commands.clone();
        self.in_background("Could not change the permission", async move {
            let groups = client.groups();
            if link {
                let mode = if members { MemberLinkMode::AllMemberLink } else { MemberLinkMode::AdminLink };
                groups.set_member_link_mode(&jid, mode).await?;
            } else {
                let mode =
                    if members { MemberShareHistoryMode::AllMemberShare } else { MemberShareHistoryMode::AdminShare };
                groups.set_member_share_history_mode(&jid, mode).await?;
            }
            let _ = commands.send(Command::More(Ask::RefreshGroup { chat }));
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    pub(super) fn chat_privacy(&mut self, chat: &str, on: bool) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        let chat = chat.to_owned();
        self.in_background("Could not change the chat's privacy", async move {
            client.groups().set_limit_sharing(&jid, on).await?;
            voice.ask(Ask::RefreshGroup { chat });
            voice.done(if on { "Advanced chat privacy is on" } else { "Advanced chat privacy is off" });
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    /// Joins a group through the card an admin sent.
    pub(super) fn accept_invite(&mut self, chat: &str, code: String, expires: i64, admin: &str) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let Some(admin) = Self::jid_of(admin) else { return };
        let voice = self.voice();
        self.in_background("Could not join the group", async move {
            let chat = jid.to_string();
            match client.groups().join_with_invite_v4(jid, &code, expires, admin).await? {
                JoinGroupResult::Joined(_) => voice.ask(Ask::Joined { chat }),
                _ => voice.done("An admin has to let you in"),
            }
            Ok::<_, whatsapp_rust::GroupError>(())
        });
    }

    /// Shows a chat we are a member of now.
    pub(super) fn joined(&mut self, chat: ChatId) {
        self.ensure_chat(&chat, None);
        self.request_group_info(&chat, true);
        self.emit_chat(&chat);
        self.tell(Tell::Open(chat));
    }

    /// Sends the newest messages of a group to people who joined it later.
    pub(super) fn share_history(&mut self, chat: &str, people: &[ChatId]) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let messages = self.recent_messages(chat, &jid);
        if messages.is_empty() {
            return self.sorry("Could not share the messages", "This group has no recent messages");
        }
        let people = Self::jids(people);
        let voice = self.voice();
        self.in_background("Could not share the messages", async move {
            let answer = client
                .groups()
                .share_group_history_with_members(jid, &people, &messages)
                .await
                .map_err(|error| error.to_string())?;
            match HistoryAnswer::from(&answer) {
                HistoryAnswer::Sent => voice.done("Recent messages sent"),
                HistoryAnswer::Unknown => voice.done("Recent messages sent, but WhatsApp has not confirmed them"),
                HistoryAnswer::Failed(error) => return Err(error),
            }
            Ok::<_, String>(())
        });
    }

    fn recent_messages(&self, chat: &str, jid: &Jid) -> Vec<wa::WebMessageInfo> {
        let since = crate::util::now() - SHARED_SECONDS;
        let rows = self.archive.messages(chat, None, SHARED_MESSAGES).unwrap_or_default();
        rows.into_iter()
            .filter(|row| row.timestamp >= since && row.known_to_phone())
            .filter_map(|row| {
                let raw = self.archive.raw(chat, &row.id).ok().flatten()?;
                let message = wa::Message::decode_from_slice(&raw).ok()?;
                let sender = Self::jid_of(&row.sender)?.to_non_ad_string();
                let mut key = wa::MessageKey::default();
                key.remote_jid = Some(jid.to_string());
                key.from_me = Some(row.from_me);
                key.id = Some(row.id.clone());
                key.participant = Some(sender.clone());
                let mut info = wa::WebMessageInfo::default();
                info.key = MessageField::some(key);
                info.message = MessageField::some(message);
                info.message_timestamp = Some(row.timestamp.max(0) as u64);
                info.participant = Some(sender);
                Some(info)
            })
            .collect()
    }

    pub(super) fn create_community(&mut self, name: String, text: String, groups: &[ChatId]) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let groups = Self::jids(groups);
        let voice = self.voice();
        self.in_background("Could not create the community", async move {
            let mut options = CreateCommunityOptions::new(name).map_err(|error| error.to_string())?;
            if !text.trim().is_empty() {
                let text = GroupDescription::new(text.trim()).map_err(|error| error.to_string())?;
                options = options.with_description(text);
            }
            let made = client.community().create(options).await.map_err(|error| error.to_string())?;
            let community = made.metadata.id;
            if !groups.is_empty() {
                let linked = client.community().link_subgroups(community, &groups).await;
                let missing = linked.map_or(groups.len(), |answer| answer.failed_groups.len());
                if missing > 0 {
                    let count = missing as u32;
                    let text = crate::i18n::ngettext(voice.locale, "{n} group is missing", "{n} groups are missing", count);
                    voice.sorry("Could not add every group", text.replace("{n}", &count.to_string()));
                }
            }
            let _ = voice.commands.send(Command::RefreshCommunities);
            voice.done("Community created");
            Ok::<_, String>(())
        });
    }

    pub(super) fn link_groups(&mut self, community: &str, groups: &[ChatId], on: bool) {
        let Some((client, jid)) = self.line_to(community) else { return };
        let groups = Self::jids(groups);
        let (commands, locale) = (self.commands.clone(), self.locale);
        self.in_background("Could not change the community", async move {
            let communities = client.community();
            let failed = if on {
                communities.link_subgroups(jid, &groups).await.map_err(|error| error.to_string())?.failed_groups
            } else {
                let answer = communities.unlink_subgroups(jid, &groups, false).await;
                answer.map_err(|error| error.to_string())?.failed_groups
            };
            let _ = commands.send(Command::RefreshCommunities);
            match failed.first() {
                Some(refused) => Err(crate::i18n::gettext(locale, "WhatsApp refused it (code {code})")
                    .replace("{code}", &refused.code.to_string())),
                None => Ok(()),
            }
        });
    }

    pub(super) fn create_subgroup(&mut self, community: &str, name: String, members: &[ChatId]) {
        let Some((client, jid)) = self.line_to(community) else { return };
        let members = Self::jids(members);
        let voice = self.voice();
        self.in_background("Could not create the group", async move {
            let made = client.community().create_subgroup(name, &members, jid).await?;
            let _ = voice.commands.send(Command::RefreshCommunities);
            voice.ask(Ask::Joined { chat: made.metadata.id.to_string() });
            Ok::<_, whatsapp_rust::CommunityError>(())
        });
    }

    pub(super) fn deactivate_community(&mut self, community: &str) {
        let Some((client, jid)) = self.line_to(community) else { return };
        let voice = self.voice();
        self.in_background("Could not deactivate the community", async move {
            client.community().deactivate(jid).await?;
            let _ = voice.commands.send(Command::RefreshCommunities);
            voice.done("Community deactivated");
            Ok::<_, whatsapp_rust::CommunityError>(())
        });
    }
}

impl From<&whatsapp_rust::GroupHistoryShareOutcome> for HistoryAnswer {
    fn from(outcome: &whatsapp_rust::GroupHistoryShareOutcome) -> Self {
        use whatsapp_rust::GroupHistoryShareOutcome as Outcome;
        match outcome {
            Outcome::NotRequested => Self::Failed("Nobody was chosen".into()),
            Outcome::Skipped(reason) => {
                log::warn!("no messages were shared: {reason:?}");
                Self::Failed("WhatsApp does not allow it here".into())
            }
            Outcome::PreparationFailed { error }
            | Outcome::UploadFailed { error, .. }
            | Outcome::BundleNotSent { error, .. } => Self::Failed(error.clone()),
            Outcome::BundleRejected { error, .. } | Outcome::BundleRetryableRejection { error, .. } => {
                Self::Failed(error.clone().unwrap_or_else(|| "WhatsApp refused it".into()))
            }
            Outcome::BundleIndeterminate { .. } => Self::Unknown,
            _ => Self::Sent,
        }
    }
}
