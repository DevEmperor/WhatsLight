//! What happened in a chat, shown between its messages: who joined, left or became an admin, a new name, a new number,
//! a new security code.

use whatsapp_rust::wacore::stanza::groups::{GroupNotificationAction as Action, GroupParticipantInfo};

use super::*;
use crate::more::Notice;

/// What a change of a group is called here, to whom it happened, and its text.
fn described(action: &Action) -> Option<(&'static str, &[GroupParticipantInfo], String)> {
    let none: &[GroupParticipantInfo] = &[];
    Some(match action {
        Action::Add { participants, reason, .. } => {
            let joined = reason.as_deref().is_some_and(|reason| reason.contains("invite"));
            (if joined { "join" } else { "add" }, participants, String::new())
        }
        Action::Remove { participants, .. } => ("remove", participants, String::new()),
        Action::Promote { participants, .. } => ("promote", participants, String::new()),
        Action::Demote { participants, .. } => ("demote", participants, String::new()),
        Action::Subject { subject, .. } => ("subject", none, subject.clone()),
        Action::Description { .. } => ("description", none, String::new()),
        Action::Locked { .. } => ("locked", none, String::new()),
        Action::Unlocked => ("unlocked", none, String::new()),
        Action::Announce => ("announce", none, String::new()),
        Action::NotAnnounce => ("everyone", none, String::new()),
        Action::MembershipApprovalMode { enabled, .. } => {
            (if *enabled { "approval" } else { "no_approval" }, none, String::new())
        }
        Action::CreatedMembershipRequests { requests, .. } => ("request", requests, String::new()),
        Action::RevokeInvite => ("link", none, String::new()),
        Action::Create { .. } => ("create", none, String::new()),
        Action::Delete { .. } => ("delete", none, String::new()),
        _ => return None,
    })
}

/// A notice from the history of the phone. The people are still named as the phone knows them.
pub(in crate::backend::worker) fn stub(info: &wa::WebMessageInfo, id: &str, by: Option<String>) -> Option<Notice> {
    use wa::web_message_info::StubType as Stub;
    let values = &info.message_stub_parameters;
    let first = || values.first().cloned().unwrap_or_default();
    let on = |yes: &'static str, no: &'static str| if first() == "on" { yes } else { no };
    let (kind, people) = match info.message_stub_type? {
        Stub::GROUP_CREATE => ("create", false),
        Stub::GROUP_CHANGE_SUBJECT => ("subject", false),
        Stub::GROUP_CHANGE_ICON => ("icon", false),
        Stub::GROUP_CHANGE_INVITE_LINK => ("link", false),
        Stub::GROUP_CHANGE_DESCRIPTION => ("description", false),
        Stub::GROUP_CHANGE_RESTRICT => (on("locked", "unlocked"), false),
        Stub::GROUP_CHANGE_ANNOUNCE => (on("announce", "everyone"), false),
        Stub::GROUP_PARTICIPANT_ADD => ("add", true),
        Stub::GROUP_PARTICIPANT_REMOVE => ("remove", true),
        Stub::GROUP_PARTICIPANT_PROMOTE => ("promote", true),
        Stub::GROUP_PARTICIPANT_DEMOTE => ("demote", true),
        Stub::GROUP_PARTICIPANT_INVITE => ("join", true),
        Stub::GROUP_PARTICIPANT_LEAVE => ("leave", true),
        Stub::GROUP_PARTICIPANT_CHANGE_NUMBER | Stub::INDIVIDUAL_CHANGE_NUMBER => ("number", true),
        Stub::E2E_IDENTITY_CHANGED => ("security", true),
        Stub::GROUP_DELETE => ("delete", false),
        _ => return None,
    };
    // Newer phones write a person as an object with the id in it
    let person = |value: &String| match serde_json::from_str::<serde_json::Value>(value) {
        Ok(serde_json::Value::Object(person)) => person.get("id").and_then(|id| id.as_str()).map(str::to_owned),
        _ => Some(value.clone()),
    };
    let whom = if people { values.iter().filter_map(person).filter(|id| id.contains('@')).collect() } else { Vec::new() };
    Some(Notice {
        id: id.to_owned(),
        at: info.message_timestamp.unwrap_or(0) as i64,
        kind: kind.to_owned(),
        who: by.unwrap_or_default(),
        whom,
        text: if matches!(kind, "subject" | "create") { first() } else { String::new() },
    })
}

impl Worker {
    /// Notes what the server says about groups and people.
    pub(super) fn notice_event(&mut self, event: &wa_events::Event) {
        use wa_events::Event as E;
        match event {
            E::GroupUpdate(update) => {
                let Some((kind, people, text)) = described(&update.action) else { return };
                let who = update.participant.as_ref().map(|jid| self.canonical(jid)).unwrap_or_default();
                let whom: Vec<ChatId> = people
                    .iter()
                    .map(|person| self.canonical(person.phone_number.as_ref().unwrap_or(&person.jid)))
                    .collect();
                let alone = whom.len() == 1 && whom[0] == who;
                let kind = match kind {
                    "add" if alone || who.is_empty() => "join",
                    "remove" if alone || who.is_empty() => "leave",
                    kind => kind,
                };
                let id = match &update.notification_id {
                    Some(id) => format!("{id}-{}", update.action_index),
                    None => format!("{kind}-{}-{}", update.timestamp.as_millis(), update.action_index),
                };
                let notice = Notice { id, at: update.timestamp.as_secs(), kind: kind.into(), who, whom, text };
                let chat = self.canonical(&update.group_jid);
                self.note(&chat, notice);
            }
            E::IdentityChange(change) => {
                let person = self.canonical(change.lid_user.as_ref().unwrap_or(&change.user));
                let at = crate::util::now();
                // One change is told twice: by the server, and by the first message with the new key
                let id = format!("security-{}", at / 600);
                self.note(&person, Notice { id, at, kind: "security".into(), who: person.clone(), ..Notice::default() });
            }
            E::ContactNumberChanged(change) => {
                let person = self.canonical(&change.new_jid);
                let old = self.canonical(&change.old_jid);
                let at = change.timestamp.as_secs();
                let notice = Notice {
                    id: format!("number-{at}"),
                    at,
                    kind: "number".into(),
                    who: person.clone(),
                    whom: vec![old.clone(), person.clone()],
                    ..Notice::default()
                };
                self.note(&old, notice.clone());
                if old != person {
                    self.note(&person, notice);
                }
            }
            _ => {}
        }
    }

    /// Keeps a notice in a chat we have, and shows it.
    fn note(&mut self, chat: &str, notice: Notice) {
        if self.archive.chat(chat).ok().flatten().is_none() {
            return;
        }
        match self.archive.put_notice(chat, &notice) {
            Ok(true) => self.tell(Tell::Notices { chat: chat.to_owned(), items: vec![notice], all: false }),
            Ok(false) => {}
            Err(error) => log::warn!("could not store a notice: {error}"),
        }
    }

    /// Notices from the history, for a chat that was just stored.
    pub(in crate::backend::worker) fn history_notices(&mut self, chat: &str, notices: Vec<Notice>) {
        let mut added = false;
        for mut notice in notices {
            notice.who = if notice.who.is_empty() { notice.who } else { self.canonical_str(&notice.who) };
            notice.whom = notice.whom.iter().map(|id| self.canonical_str(id)).collect();
            added |= self.archive.put_notice(chat, &notice).unwrap_or(false);
        }
        if added {
            self.emit_notices(chat);
        }
    }

    pub(in crate::backend::worker) fn emit_notices(&self, chat: &str) {
        match self.archive.notices(chat) {
            Ok(items) => self.tell(Tell::Notices { chat: chat.to_owned(), items, all: true }),
            Err(error) => log::warn!("could not read the notices of a chat: {error}"),
        }
    }
}
