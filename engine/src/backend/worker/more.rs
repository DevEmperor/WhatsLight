//! Answers the commands of [`crate::more`].

use super::*;
use crate::more::{Ask, Tell};
use whatsapp_rust::prelude::MessageField;

mod calls;
mod channels;
mod comments;
mod details;
mod groups;
mod lists;
mod marks;
mod messages;
mod notices;
mod outbox;
mod passed;
mod people;
mod portraits;
mod privacy;
mod reports;
mod sending;
mod status;
mod storage;
#[cfg(test)]
mod tests;

pub(super) use notices::stub as notice_from_history;
pub(super) use people::{ban_text, passkey_wanted};
pub(super) use portraits::set_aside;
pub(super) use sending::{as_sent, join_album, large, make_note, prepare_large};

/// What these commands remember between two events.
#[derive(Default)]
pub(super) struct State {
    outbox: outbox::Outbox,
    /// What the files handed to `send_files` right now belong to
    pub(super) album: Option<sending::Album>,
    /// The camera and whether it was on, from before the screen took its place
    screen: Option<(Option<String>, bool)>,
    /// A call that rings while another one is running
    second: Option<crate::calls::Call>,
    /// Chats whose files go to a folder of their own
    folders: std::collections::BTreeMap<ChatId, PathBuf>,
    /// The phone is asked for all chats when it links this computer
    pub(super) full_history: bool,
    /// Rings when the next scheduled message is due
    alarm: Option<tokio::task::JoinHandle<()>>,
    /// Status updates WhatsApp hears right now that they were seen
    status_reads: std::collections::HashSet<String>,
    /// Messages others delete for everyone can be shown again
    keep_deleted: bool,
    /// And so can pictures that are not theirs any more
    keep_portraits: bool,
}

/// Lets a task of its own speak to the window and to the worker.
#[derive(Clone)]
struct Voice {
    events: std::sync::mpsc::Sender<Event>,
    waker: Waker,
    commands: mpsc::UnboundedSender<Command>,
    locale: crate::i18n::Locale,
}

impl Voice {
    fn say(&self, event: Event) {
        let _ = self.events.send(event);
        self.waker.wake();
    }

    fn tell(&self, tell: Tell) {
        self.say(Event::More(tell));
    }

    fn done(&self, what: &str) {
        self.tell(Tell::Done(crate::i18n::told(self.locale, what)));
    }

    /// Says that something asked for could not be done.
    fn sorry(&self, what: &str, error: impl std::fmt::Display) {
        let what = crate::i18n::told(self.locale, what);
        let error = failure_text(self.locale, &error.to_string());
        self.say(Event::Error(crate::i18n::fill(
            &crate::i18n::gettext(self.locale, "{what}: {error}"),
            &[("what", &what), ("error", &error)],
        )));
    }

    fn offline(&self) {
        self.say(Event::Error(crate::i18n::gettext(self.locale, "Not connected to WhatsApp").into_owned()));
    }

    fn ask(&self, ask: Ask) {
        let _ = self.commands.send(Command::More(ask));
    }
}

impl Worker {
    pub(super) fn tell(&self, tell: Tell) {
        self.emit(Event::More(tell));
    }

    pub(super) fn done(&self, what: &str) {
        self.voice().done(what);
    }

    fn voice(&self) -> Voice {
        Voice {
            events: self.events.clone(),
            waker: self.waker.clone(),
            commands: self.commands.clone(),
            locale: self.locale,
        }
    }

    fn sorry(&self, what: &str, error: impl std::fmt::Display) {
        self.voice().sorry(what, error);
    }

    /// The connection and the address of a chat, or a word about why there is none.
    fn line_to(&self, chat: &str) -> Option<(Arc<Client>, Jid)> {
        let line = self.connected_client().zip(Self::jid_of(chat));
        if line.is_none() {
            self.voice().offline();
        }
        line
    }

    /// Somebody reacted to a message of ours just now.
    pub(super) fn tell_reaction(&self, chat: &str, id: &str, sender: &str, at: i64) {
        let Ok(Some(message)) = self.archive.message(chat, id) else { return };
        if let Some(reaction) = message.reactions.iter().find(|reaction| reaction.sender == sender) {
            self.tell(Tell::Event(
                "reaction",
                serde_json::json!({"chat": chat, "id": id, "sender": sender, "emoji": reaction.emoji, "at": at}),
            ));
        }
    }

    /// The phone hears it while it links the computer, so an open code is made anew.
    pub(super) async fn full_history(&mut self, on: bool) {
        let changed = std::mem::replace(&mut self.more.full_history, on) != on;
        if changed && self.handle.is_some() && matches!(self.status, LinkStatus::Unlinked { .. }) {
            self.stop_bot().await;
            self.start_bot().await;
        }
    }

    /// Runs a request and reports only its failure.
    fn in_background<F, T, E>(&self, what: &'static str, work: F)
    where
        F: std::future::Future<Output = Result<T, E>> + Send + 'static,
        T: Send + 'static,
        E: std::fmt::Display + Send + 'static,
    {
        let voice = self.voice();
        tokio::spawn(async move {
            if let Err(error) = work.await {
                voice.sorry(what, error);
            }
        });
    }

    pub(super) fn handle_more(&mut self, ask: Ask) {
        match ask {
            Ask::SendSet(set) => self.send_set(*set),
            Ask::ImportStickers { path } => {
                let commands = self.commands.clone();
                let packs = self.packs_dir();
                tokio::task::spawn_blocking(move || {
                    let result = crate::backend::sticker_import::import_archive(&path, &packs);
                    let _ = commands.send(Command::StickerPackImported { result });
                });
            }
            Ask::Retry { chat, id } => self.retry(&chat, &id),
            Ask::PinFor { chat, id, time } => self.set_pin(chat, id, Some(time.into())),
            Ask::Keep { chat, id, on } => self.keep(chat, id, on),
            Ask::KeptHere { chat, id, on } => self.kept_here(&chat, &id, on),
            Ask::RevokeAsAdmin { chat, id } => self.revoke_as_admin(chat, id),
            Ask::EditCaption { chat, id, text } => self.edit_caption(chat, id, text),
            Ask::Report { chat, messages } => self.report(&chat, &messages),
            Ask::ReportToAdmins { chat, messages } => self.report_to_admins(&chat, messages),
            Ask::Hunt(hunt) => self.hunt(hunt),
            Ask::Comment { chat, id, text } => self.send_comment(chat, id, text),
            Ask::Commented { chat, id, text, comment } => self.commented(&chat, &id, &text, &comment),

            Ask::SendCards { chat, people } => self.send_cards(&chat, &people),
            Ask::SendPollWith { chat, poll } => self.send_poll_with(&chat, poll),
            Ask::SendEvent { chat, plan } => self.send_event(chat, plan, None),
            Ask::EventReady { chat, plan, link } => self.send_event(chat, plan, Some(link)),
            Ask::AnswerEvent { chat, id, answer, guests } => self.answer_event(chat, id, answer, guests),
            Ask::AnsweredHere { chat, id, answer, guests } => {
                let at = crate::util::now() * 1000;
                self.answered_here(&chat, &id, crate::archive::EventAnswer { person: self.me(), answer, guests, at });
            }
            Ask::SendPlace { chat, latitude, longitude, name, address } => {
                self.send_place(&chat, (latitude, longitude), name, address);
            }
            Ask::Schedule { chat, text, at } => self.schedule(chat, text, at),
            Ask::ScheduledHere(message) => self.scheduled_here(&message),
            Ask::Unschedule { chat, id } => self.unschedule(chat, id),
            Ask::UnscheduledHere { chat, id } => self.unscheduled_here(&chat, &id),
            Ask::LoadScheduled => self.emit_scheduled(),
            Ask::Due => self.scheduled_due(),

            Ask::LoadJoinRequests { chat } => self.load_join_requests(chat),
            Ask::AnswerJoinRequest { chat, people, accept } => self.answer_join_request(chat, &people, accept),
            Ask::MemberTag { chat, text } => self.member_tag(&chat, text),
            Ask::MemberRight { chat, right, members } => self.member_right(chat, &right, members),
            Ask::RefreshGroup { chat } => self.request_group_info(&chat, true),
            Ask::LoadTags { chat } => self.emit_tags(&chat),
            Ask::TagHere { chat, text } => self.tag_here(&chat, None, &text),
            Ask::ChatPrivacy { chat, on } => self.chat_privacy(&chat, on),
            Ask::AcceptInvite { chat, code, expires, admin } => self.accept_invite(&chat, code, expires, &admin),
            Ask::Joined { chat } => self.joined(chat),
            Ask::ShareHistory { chat, people } => self.share_history(&chat, &people),
            Ask::CreateCommunity { name, text, groups } => self.create_community(name, text, &groups),
            Ask::LinkGroups { community, groups } => self.link_groups(&community, &groups, true),
            Ask::UnlinkGroup { community, group } => self.link_groups(&community, &[group], false),
            Ask::CreateSubgroup { community, name, members } => self.create_subgroup(&community, name, &members),
            Ask::DeactivateCommunity { community } => self.deactivate_community(&community),

            Ask::SaveList { id, name, chats } => self.save_list(id, &name, &chats),
            Ask::DeleteList { id } => self.delete_list(id),
            Ask::OrderLists { ids } => self.order_lists(&ids),
            Ask::OrderFavorites { ids } => self.order_favorite_chats(&ids),
            Ask::PutInList { id, chat, on } => self.put_in_list(id, chat, on),
            Ask::ClearChatWhole { chat } => self.clear_chat_whole(chat),
            Ask::ClearedWhole { chat, through } => self.cleared_whole(&chat, through),

            Ask::LoadAccount => self.emit_account_facts(),
            Ask::LoadPerson { id } => self.load_person(id),
            Ask::FindUsername { name, key } => self.find_username(name, key),
            Ask::ForgetContact { id } => self.remove_contact(id),
            Ask::LoadSecurityCode { id } => self.load_security_code(id),
            Ask::DefaultTimer { seconds } => self.default_timer(seconds),
            Ask::DefaultTimerSet { seconds } => self.default_timer_set(seconds),
            Ask::About { text, emoji, seconds } => self.about(text, emoji, seconds),
            Ask::LoadUsername => self.load_username(),
            Ask::CheckUsername { name } => self.check_username(name),
            Ask::SetUsername { name } => self.set_username(name),
            Ask::SetUsernameKey { key } => self.set_username_key(key),
            Ask::AccountReport { kind, action } => self.account_report(kind, &action),
            Ask::SaveReport { kind } => self.save_report(&kind),
            Ask::PassedOn { chat, until, messages } => self.file_passed_on(chat, until, messages),
            Ask::LinkPreviews { on } => self.link_previews(on),
            Ask::LoadExcept { kind } => self.load_except(kind),
            Ask::SaveExcept { kind, people } => self.save_except(kind, people),
            Ask::LoadLimits => self.load_limits(),
            Ask::TryProxy { address } => self.try_proxy(address),

            Ask::StatusVideo { attempt, path, caption } => self.status_video(attempt, path, &caption),
            Ask::StatusVoice { attempt, path, background } => self.status_voice(attempt, path, background),
            Ask::StatusText { attempt, text, background, font } => self.status_text(attempt, text, background, font),
            Ask::StatusAgain { id } => self.status_again(id),
            Ask::StatusReady { attempt, message, content, background } => {
                self.status_ready(attempt, *message, *content, background);
            }
            Ask::StatusSent { attempt, id, content, background, raw } => {
                self.status_sent(attempt, id, *content, background, &raw);
            }
            Ask::ReplyStatus { id, text } => self.reply_status(&id, text),
            Ask::ReactStatus { id, emoji } => self.react_status(id, emoji),
            Ask::DeleteStatus { id } => self.delete_status(id),
            Ask::StatusGone { id } => self.status_gone(&id),
            Ask::TellStatusReads => self.tell_status_reads(),
            Ask::StatusReadsTold { ids, sent } => self.status_reads_told(&ids, sent),
            Ask::MuteStatus { person, on } => self.mute_status(&person, on),
            Ask::LoadStatusViewers { id } => self.emit_status_viewers(id),
            Ask::StatusAudience { mode, people } => self.status_audience(&mode, &people),
            Ask::LoadStatusAudience => {
                self.emit_status_audience();
                self.emit_muted_status();
            }

            Ask::FindChannel { link } => self.find_channel(&link),
            Ask::BrowseChannels { text, view, category, after } => {
                self.browse_channels(serde_json::json!({ "text": text, "view": view, "category": category, "after": after }));
            }
            Ask::FollowChannel { id } => self.follow_channel(&id),
            Ask::LoadInsights { chat } => self.load_insights(&chat),
            Ask::InviteChannelAdmins { chat, name, people, text } => self.invite_channel_admins(&chat, &name, &people, &text),
            Ask::SendAdminInvite { chat, name, person, text, expires } => self.send_admin_invite(chat, name, &person, text, expires),
            Ask::AcceptChannelAdmin { chat } => self.accept_channel_admin(&chat),
            Ask::LoadFollowers { chat } => self.load_followers(&chat),
            Ask::DismissChannelAdmin { chat, person } => self.dismiss_channel_admin(chat, &person),
            Ask::ChannelFollowed { chat, name } => self.channel_followed(chat, &name),
            Ask::ChannelReact { chat, id, emoji } => self.channel_react(chat, id, emoji),
            Ask::ChannelReacted { chat, id, emoji } => self.channel_reacted(&chat, &id, &emoji),
            Ask::LoadChannelPosts { chat, older } => self.load_channel_posts(chat, older),
            Ask::ChannelPosts { chat, posts, older } => self.channel_posts(chat, posts, older),
            Ask::CreateChannel { name, text } => self.create_channel(name, text),
            Ask::EditChannel { chat, name, text } => self.edit_channel(&chat, name, text),
            Ask::ChannelRenamed { chat, name } => self.channel_renamed(&chat, &name),
            Ask::DeleteChannel { chat } => self.delete_channel(chat),
            Ask::ChannelDeleted { chat } => self.channel_deleted(&chat),
            Ask::PostToChannel { chat, text } => self.post_to_channel(chat, text),
            Ask::ChannelVote { chat, id, options } => self.channel_vote(&chat, &id, &options),
            Ask::VoteFailed { chat, id, votes, vote } => self.vote_failed(&chat, &id, votes, &vote),
            Ask::EditPost { chat, id, text } => self.edit_post(chat, id, text),
            Ask::DeletePost { chat, id } => self.delete_post(chat, id),
            Ask::PostChanged { chat, id, text } => self.post_changed(&chat, &id, text),
            Ask::ChannelPicture { chat, path } => self.channel_picture(chat, path),
            Ask::LoadChannel { chat } => self.load_channel(&chat),

            Ask::CreateCallLink { video } => self.create_call_link(video),
            Ask::RaiseHand { on } => self.raise_hand(on),
            Ask::CallReaction { emoji } => self.call_reaction(&emoji),
            Ask::AddToCall { people } => self.add_to_call(&people),
            Ask::AdmitToCall { person, on } => self.admit_to_call(&person, on),
            Ask::CallApproval { on } => self.call_approval(on),
            Ask::ShareScreen { on } => self.share_screen(on),
            // Answered in `handle_command`, they have to wait for something
            Ask::ScreenChosen { .. } | Ask::AnswerSecond { .. } | Ask::FullHistory { .. } => {}

            Ask::Remind { chat, id, at } => self.remind(&chat, &id, at),
            Ask::Reminded { chat, id } => self.reminded(&chat, &id),
            Ask::ForgetReminder { chat, id } => self.forget_reminder(&chat, &id),
            Ask::LoadReminders => self.emit_reminders(),
            Ask::SaveMark(mark) => self.save_mark(mark),
            Ask::DeleteMark { mark } => self.delete_mark(&mark),
            Ask::MarkMessages { mark, messages, on } => self.mark_messages(&mark, &messages, on),
            Ask::LoadMarks => self.emit_marks(),
            Ask::LoadMarkedWith { mark } => self.load_marked_with(mark),
            Ask::LoadVersions { chat, id } => self.load_versions(chat, id),
            Ask::KeepDeleted { on } => self.more.keep_deleted = on,
            Ask::LoadDeleted => self.emit_deleted(),
            Ask::KeepPortraits { on } => self.more.keep_portraits = on,
            Ask::LoadPortraits { person } => self.emit_portraits(person),
            Ask::DeletePortrait { portrait } => self.delete_portrait(portrait),
            Ask::ShowDeleted { chat, id } => self.show_deleted(&chat, &id),
            Ask::NoAnswer { chat, through } => self.no_answer(&chat, through),
            Ask::Readers { chat, message } => {
                if let Some(receipts) = self.receipts_of(chat, message) {
                    self.tell(Tell::Readers(receipts));
                }
            }
            Ask::FindDay { chat, from } => {
                let found = self.archive.message_of_day(&chat, from).unwrap_or_default();
                self.tell(Tell::FoundDay { chat, from, found });
            }
            Ask::ReadQuietly { chat, noted } => self.read_quietly(chat, noted),
            Ask::TellRead { chat } => self.tell_read(chat),

            Ask::LoadFiles => self.load_files(),
            Ask::DeleteFiles { files } => self.delete_files(files),
            Ask::TrimFiles { limit } => self.trim_files(limit),
            Ask::FilesDeleted { files } => self.files_deleted(files),
            Ask::ChatFolders { folders } => self.more.folders = folders,
            Ask::Backup { path, password } => self.back_up(path, password),
            Ask::Restore { path, password } => self.restore(&path, &password),
        }
    }

    /// Looks at every event of the library before ZapFast's own code does.
    pub(super) fn more_event(&mut self, event: &wa_events::Event) {
        if let wa_events::Event::Connected(_) = event {
            self.more.outbox.connected();
            self.wait_for_scheduled();
            // Once the worker itself knows that there is a connection
            self.voice().ask(Ask::TellStatusReads);
        }
        self.notice_event(event);
        self.list_event(event);
        self.status_event(event);
        self.channel_event(event);
    }

    /// Messages that change other messages and would otherwise be dropped. True if there is nothing left to do.
    pub(super) fn more_message(
        &mut self,
        chat: &str,
        sender: &str,
        from_me: bool,
        base: &wa::Message,
        info: &MessageInfo,
    ) -> bool {
        if let Some(keep) = base.keep_in_chat_message.as_option() {
            let on = keep.keep_type == Some(wa::KeepType::KEEP_FOR_ALL);
            if let Some(id) = keep.key.as_option().and_then(|key| key.id.clone()) {
                self.kept_here(chat, &id, on);
            }
            return true;
        }
        if base.event_message.is_set() {
            let creator = info.source.sender.to_non_ad_string();
            let _ = self.archive.put_event_creator(chat, &info.id, &creator);
        }
        let sender = if from_me { self.me() } else { sender.to_owned() };
        if let Some(label) = base.protocol_message.as_option().and_then(|protocol| protocol.member_label.as_option()) {
            self.tag_here(chat, Some(&sender), label.label.as_deref().unwrap_or_default());
            return true;
        }
        self.event_answer(chat, &sender, base, info)
    }

    /// A message as WhatsApp refers to it: with its author in groups.
    fn message_key(
        &self,
        chat: &str,
        jid: &Jid,
        id: &str,
    ) -> Result<(whatsapp_rust::MessageId, Option<Jid>, bool), String> {
        let message = self.archive.message(chat, id).ok().flatten();
        let message = message.ok_or("This message is not stored on this computer")?;
        let author = (jid.is_group() && !message.from_me).then(|| Self::jid_of(&message.sender)).flatten();
        let id = whatsapp_rust::MessageId::new(id).map_err(|error| error.to_string())?;
        Ok((id, author, message.from_me))
    }

    fn keep(&mut self, chat: ChatId, id: String, on: bool) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let (message, author, mine) = match self.message_key(&chat, &jid, &id) {
            Ok(key) => key,
            Err(error) => return self.sorry("Could not keep the message", error),
        };
        let voice = self.voice();
        self.in_background("Could not keep the message", async move {
            let target = whatsapp_rust::MessageRef::new(&jid, message, author.as_ref(), mine)
                .map_err(|error| error.to_string())?;
            client.keep_message(&target, on).await.map_err(|error| error.to_string())?;
            voice.ask(Ask::KeptHere { chat, id, on });
            Ok::<_, String>(())
        });
    }

    fn kept_here(&mut self, chat: &str, id: &str, on: bool) {
        if let Err(error) = self.archive.set_kept(chat, id, on) {
            log::warn!("could not store a kept message: {error}");
        }
        self.emit_kept(chat);
    }

    pub(super) fn emit_kept(&self, chat: &str) {
        self.tell(Tell::Kept { chat: chat.into(), ids: self.archive.kept(chat).unwrap_or_default() });
    }

    fn revoke_as_admin(&mut self, chat: ChatId, id: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let sender = self.archive.message(&chat, &id).ok().flatten().and_then(|row| Self::jid_of(&row.sender));
        let Some(sender) = sender else {
            return self.sorry("Could not delete the message", "This message is not stored on this computer");
        };
        let (files, restore) = self.start_revoke(&chat, &id);
        let commands = self.commands.clone();
        let locale = self.locale;
        tokio::spawn(async move {
            let answer = client.revoke_message_raw(jid, id.clone(), RevokeType::Admin { original_sender: sender }).await;
            let _ = commands.send(match answer {
                Ok(_) => Command::RevokeAccepted { chat, id, files },
                Err(error) => Command::RevokeFailed {
                    chat,
                    id,
                    restore,
                    error: crate::i18n::gettext(locale, "Could not delete the message for everyone: {error}")
                        .replace("{error}", &failure_text(locale, &error.to_string())),
                },
            });
        });
    }

    /// Reports the last messages of a chat, or chosen ones, to WhatsApp.
    fn report(&mut self, chat: &str, messages: &[String]) {
        use whatsapp_rust::spam_report::{SpamFlow, SpamReportRequest};
        let Some((client, jid)) = self.line_to(chat) else { return };
        let subject = self.archive.chat(chat).ok().flatten().filter(|_| jid.is_group()).map(|chat| chat.name);
        let rows: Vec<Message> = if messages.is_empty() {
            let newest = self.archive.messages(chat, None, 40).unwrap_or_default();
            newest.into_iter().rev().filter(|row| !row.from_me && row.known_to_phone()).take(5).collect()
        } else {
            messages.iter().filter_map(|id| self.archive.message(chat, id).ok().flatten()).collect()
        };
        if rows.is_empty() {
            return self.sorry("Could not report", "There is no message to report");
        }
        let flow = || match (messages.is_empty(), jid.is_group()) {
            (false, _) => SpamFlow::MessageMenu,
            (true, true) => SpamFlow::GroupInfoReport,
            (true, false) => SpamFlow::ContactInfo,
        };
        let requests: Vec<SpamReportRequest> = rows
            .iter()
            .map(|row| {
                let sender = Self::jid_of(&row.sender);
                let mut request = SpamReportRequest::default();
                request.message_id = row.id.clone();
                request.message_timestamp = row.timestamp.max(0) as u64;
                request.from_jid = Some(jid.clone());
                request.participant_jid = sender.filter(|_| jid.is_group());
                request.group_jid = jid.is_group().then(|| jid.clone());
                request.group_subject = subject.clone();
                request.spam_flow = flow();
                request.raw_message = self.archive.raw(chat, &row.id).ok().flatten();
                request
            })
            .collect();
        let voice = self.voice();
        self.in_background("Could not report", async move {
            for request in requests {
                client.send_spam_report(request).await?;
            }
            voice.done("Report sent to WhatsApp");
            Ok::<_, whatsapp_rust::request::IqError>(())
        });
    }
}
