//! What the engine reports.

use std::path::PathBuf;
use std::time::Instant;

use engine::backend::{Event, LinkStatus, Refusal, Unsent};
use engine::model::{Chat, Content, InviteTarget, Media, MediaState, Message};
use engine::more::Ask;
use engine::privacy::PrivacyKind;
use engine::{group_admin, new_group, util};
use serde_json::json;

use crate::app::{App, Presence, Typing};
use crate::closed::is_closed;
use crate::language::{locale, say, tr};
use crate::panes::MAIN;

/// Older messages than this arrive after a time offline and notify nobody.
const FRESH: i64 = 60;
/// How long a group stays quiet after a notification, if it should.
const CALM: i64 = 600;

impl App {
    pub(crate) fn event(&mut self, event: Event) {
        match event {
            Event::Link(status) => self.link_changed(status),
            Event::AccountRemoved => self.removed = true,
            Event::Me { id, lid, name, about } => {
                (self.me, self.me_lid, self.me_name, self.me_about) = (Some(id), lid, name, about);
                self.linked = true;
                self.changes.contacts = true;
                self.changed_everywhere();
            }
            Event::Syncing(on) => {
                self.syncing = on;
                if !on {
                    self.sync_percent = None;
                }
                self.changes.side = true;
            }
            Event::SyncProgress(percent) => {
                self.sync_percent = Some(percent);
                self.changes.side = true;
            }
            Event::ConnectionError(text) => self.fail(text),

            // Chats and people
            Event::Chats(chats) => self.chats_loaded(chats),
            Event::ChatUpdated(chat) => self.chat_updated(*chat),
            Event::ChatRemoved { chat } => {
                self.chats.retain(|known| known.id != chat);
                self.index_chats();
                self.conversations.remove(&chat);
                self.drafts.remove(&chat);
                self.in_pane_of(&chat, |app| {
                    app.open_chat = None;
                    app.info = None;
                    app.divider = None;
                });
                self.kept_gone(&chat, None);
                self.changed_everywhere();
            }
            Event::ChatCleared { chat, through, delete_starred, .. } => {
                self.kept_gone(&chat, None);
                let stars = if delete_starred { None } else { self.stars.get(&chat).cloned() }.unwrap_or_default();
                if let Some(conversation) = self.conversations.get_mut(&chat) {
                    conversation.messages.retain(|message| message.timestamp > through || stars.contains(&message.id));
                    conversation.complete = true;
                }
                if delete_starred {
                    self.stars.remove(&chat);
                    self.starred.retain(|star| star.message.chat != chat || star.message.timestamp > through);
                    self.in_every_pane(|app| {
                        app.chat_starred.retain(|star| star.message.chat != chat || star.message.timestamp > through);
                    });
                }
                if let Some(pins) = self.pins.get_mut(&chat) {
                    pins.retain(|pin| stars.contains(&pin.id));
                }
                self.in_pane_of(&chat, |app| app.divider = None);
                self.changed_everywhere();
            }
            Event::Contacts(contacts) => {
                for contact in contacts {
                    self.contacts.insert(contact.id.clone(), contact);
                }
                self.changes.contacts = true;
                self.changed_everywhere();
            }
            Event::Avatar { id, full, path, changed } => {
                if full {
                    if path.is_some() {
                        self.out.event("picture_full", json!({ "id": id, "path": path }));
                    }
                    self.large_picture_came(&id, path, changed);
                    return;
                }
                let known = self.avatars.insert(id.clone(), path.clone()).flatten();
                if changed || known != path {
                    *self.avatar_versions.entry(id.clone()).or_default() += 1;
                    let version = self.avatar_versions[&id];
                    self.tell_every_pane("picture", &json!({ "id": id, "path": path, "version": version }));
                }
            }
            Event::Blocklist { state, error } => {
                self.blocklist = state;
                if let Some(error) = error {
                    self.fail(error.message(locale()));
                }
                self.changes.chats = true;
                self.changes.side = true;
            }
            Event::BlocklistMapped { chats, state, .. } => {
                self.blocklist = state;
                self.chats_loaded(chats);
            }
            Event::Communities(communities) => {
                self.communities = communities;
                self.changes.chats = true;
                self.changes.side = true;
            }
            Event::CommunitiesRefreshFailed(error) => log::warn!("the communities could not be read: {error}"),
            Event::SubgroupJoined { subgroup, error, .. } => match error {
                Some(error) => self.fail(error),
                None => self.open_chat(subgroup, None),
            },
            Event::Presence { id, online, last_seen } => {
                self.presence.insert(id, Presence { online, last_seen });
                self.changes.side = true;
            }
            Event::Typing { chat, sender, activity } => {
                let typing = self.typing.entry(chat.clone()).or_default();
                typing.retain(|one| one.sender != sender);
                if let Some(activity) = activity {
                    typing.push(Typing { sender, activity, since: Instant::now() });
                }
                if typing.is_empty() {
                    self.typing.remove(&chat);
                }
                self.changes.chats = true;
                self.timeline_changed |= self.pane_of(&chat).is_some();
            }
            Event::Drafts(drafts) => {
                for (chat, text) in drafts {
                    self.drafts.entry(chat).or_insert(text);
                }
                self.changes.chats = true;
            }

            // Messages
            Event::Messages { chat, messages, older, complete } => {
                if messages.iter().any(|message| matches!(message.content, Content::Call { .. })) {
                    self.send(engine::backend::Command::LoadCallLog);
                }
                if !older {
                    messages.iter().for_each(|message| self.words_came(message));
                }
                self.messages_arrived(&chat, messages, older, complete);
            }
            Event::MessageUpdated(message) => self.message_updated(*message),
            Event::MessageDeleted { chat, id } => self.message_deleted(&chat, &id),
            Event::Incoming { chat, message, notify } => {
                if self.settings.auto_transcribe
                    && !message.from_me
                    && matches!(message.content, Content::Audio { voice_note: true, .. })
                    && self.chat(&chat).is_some_and(|chat| !chat.locked)
                {
                    self.transcribe(&message.id, true);
                }
                if let Some(typing) = self.typing.get_mut(&chat) {
                    typing.retain(|one| one.sender != message.sender);
                    if typing.is_empty() {
                        self.typing.remove(&chat);
                    }
                    self.changes.chats = true;
                    self.timeline_changed = true;
                }
                if notify {
                    self.notify(&chat, &message);
                }
                // Also those from while this computer was off, they come without a notification
                self.unseen.entry(chat).or_insert(message.timestamp);
            }
            Event::OlderFetched { chat, more, silent } => {
                self.older_answered(&chat, more, silent);
                if !silent && more {
                    // What the phone sent is in the archive now
                    self.in_pane_of(&chat, Self::load_older);
                }
            }
            Event::HistoryUnavailable { chat, error } => {
                if let Some(conversation) = self.conversations.get_mut(&chat) {
                    conversation.loading_older = false;
                }
                self.in_pane_of(&chat, |app| app.wanted = None);
                self.fail(error);
            }
            Event::PhoneSilent(text) => self.toast(text),
            Event::PhoneAnswered => {}
            Event::Stars { chat, ids } => {
                self.stars.insert(chat, ids.into_iter().collect());
                self.timeline_changed = true;
            }
            Event::StarChanged { chat, message, starred, local } => {
                if self.pane_where(|app| app.starred_in.as_ref() == Some(&chat)).is_some() {
                    self.send(engine::backend::Command::LoadStarredIn { chat: chat.clone() });
                }
                self.changes.side = true;
                let stars = self.stars.entry(chat).or_default();
                if starred {
                    stars.insert(message);
                } else {
                    stars.remove(&message);
                }
                if local {
                    self.toast(if starred { tr("Message starred") } else { tr("Message unstarred") });
                }
                if self.page == "starred" {
                    self.send(engine::backend::Command::LoadStarred);
                }
                self.timeline_changed = true;
            }
            Event::Transcripts(list) => {
                self.speech_done(&list);
                self.transcripts.extend(list);
                self.timeline_changed = true;
                self.changes.side = true;
            }
            Event::StarredList(list) => {
                self.starred = list;
                self.changes.side = true;
            }
            Event::StarredInChat { chat, list } => {
                self.in_every_pane(|app| {
                    if app.starred_in.as_ref() == Some(&chat) {
                        app.chat_starred.clone_from(&list);
                        app.changes.side = true;
                    }
                });
            }
            Event::Pins { chat, items } => {
                self.pins.insert(chat, items);
                self.timeline_changed = true;
            }
            Event::PinChanged { chat, duration, .. } => {
                self.toast(if duration.is_some() { tr("Message pinned") } else { tr("Message unpinned") });
                self.send(engine::backend::Command::LoadPins(chat));
            }
            Event::SearchHits { query, messages } => {
                if query == self.search.trim() {
                    self.search_hits = messages;
                    self.search_hits_for = query;
                    self.changes.chats = true;
                }
            }
            Event::ChatHits { chat, request, messages, .. } => {
                self.in_pane_of(&chat, |app| {
                    if request == app.chat_search_request {
                        app.chat_search_hits = messages;
                        app.changes.side = true;
                    }
                });
            }
            // What was found before does not belong to the words that are there now
            Event::ChatSearchFailed(request) => self.in_every_pane(|app| {
                if request == app.chat_search_request {
                    app.chat_search_hits.clear();
                    app.changes.side = true;
                }
            }),
            Event::Receipts(receipts) => {
                let message = self.find(&receipts.message).cloned();
                let pane = message.as_ref().and_then(|message| self.pane_of(&message.chat)).unwrap_or(self.pane);
                self.in_pane(pane, |app| {
                    app.receipts = Some(receipts);
                    if let Some(message) = message {
                        app.tell_receipts(&message);
                    }
                });
            }
            Event::CallLogClearFailed => self.fail(tr("The call history could not be cleared")),
            Event::UnlinkRefused => {
                self.fail(tr("Your chats can't be opened, so they can't be deleted either. Log out on your phone under Linked devices"));
            }
            Event::ChatsKept(kept) => self.more.chats_kept = kept,
            Event::ForwardLimit { limit, .. } => self.out.event("forward_limit", json!({ "limit": limit })),
            Event::SendRefused { chat, quoting, unsent, reason } => self.refused(&chat, quoting, unsent, reason),
            Event::PollCreated { error, .. } => {
                if let Some(error) = error {
                    let said = engine::model::PollRefusal::of_text(locale(), &error).map(|said| said.into_owned());
                    self.fail(said.unwrap_or(error));
                }
            }
            Event::PollVoted { message, error, .. } => {
                self.poll_voting.remove(&message);
                self.timeline_changed = true;
                if let Some(error) = error {
                    self.fail(error);
                }
            }
            Event::InteractiveReplyState { message, pending, .. } => {
                if pending {
                    self.interactive_sending.insert(message);
                } else {
                    self.interactive_sending.remove(&message);
                }
                self.timeline_changed = true;
            }
            Event::LinkPreview { url, preview } => {
                self.in_every_pane(|app| {
                    if let Some((known, page)) = &mut app.preview
                        && *known == url
                    {
                        page.clone_from(&preview);
                        app.changes.side = true;
                    }
                });
            }

            // Files
            Event::Media { card, chat, message, result } => self.file_arrived(&chat, &message, card, result),
            Event::Motion { chat, message, result } => {
                self.change_motion(&chat, &message, |motion| {
                    motion.state = MediaState::Idle;
                    motion.path = result.as_ref().ok().cloned();
                });
                if let Err(error) = result {
                    self.fail(error);
                }
            }
            Event::DownloadProgress { message, percent, .. } => {
                self.downloads.insert(message, percent);
                self.timeline_changed = true;
            }
            Event::UploadProgress { id, gate, chat, name, percent, seconds_left } => {
                match self.uploads.iter_mut().find(|upload| upload.id == id) {
                    Some(upload) => (upload.percent, upload.seconds_left) = (percent, seconds_left),
                    // A later report belongs to an upload that was cancelled
                    None if percent == 0 => {
                        self.uploads.push(engine::model::Upload { id, gate, chat, name, percent, seconds_left });
                    }
                    None => {}
                }
                self.changes.side = true;
            }
            Event::UploadEnded { id } => {
                self.uploads.retain(|upload| upload.id != id);
                self.changes.side = true;
            }
            Event::ChatMedia { chat, around, items } => {
                let title = self.title_of(&chat);
                self.media.seen = items.iter().map(|item| (item.id.clone(), (chat.clone(), item.path.clone()))).collect();
                let items: Vec<_> = items
                    .iter()
                    .map(|item| {
                        let me = self.is_me(&item.sender);
                        json!({
                            "message": item.id, "video": item.video, "path": item.path, "sender": item.sender,
                            "colour": crate::names::colour(&item.sender),
                            "name": if me { tr("You").into() } else { self.person(&item.sender, item.sender_name.as_deref()) },
                            "time": util::moment_stamp(locale(), item.timestamp), "chat": chat,
                            "starred": self.stars.get(&chat).is_some_and(|stars| stars.contains(&item.id)),
                            "reaction": self.find(&item.id).and_then(|message| self.own_reaction(message)),
                            "gone": self.find(&item.id).is_some_and(|message| self.is_shown_deleted(message)),
                            "thumbnail": item.thumbnail.as_ref().map(|bytes| crate::pictures::keep(&item.id, bytes)),
                        })
                    })
                    .collect();
                self.out.event("gallery", json!({ "chat": chat, "title": title, "around": around, "items": items }));
            }
            Event::ChatShared { request, result } => {
                let Ok(shared) = result else { return };
                if let Some(pane) = self.pane_where(|app| app.info.as_ref().is_some_and(|info| info.request == request)) {
                    self.in_pane(pane, |app| {
                        if let Some(info) = &mut app.info {
                            info.shared = Some(shared);
                        }
                    });
                    self.changes.side = true;
                }
            }
            Event::ChatSharedChanged(chat) => self.in_every_pane(|app| {
                let request = app.next_request();
                if let Some(info) = app.info.as_mut().filter(|info| info.chat == chat) {
                    info.request = request;
                    app.send(engine::backend::Command::ListChatShared { chat: chat.clone(), request });
                }
            }),
            Event::StorageStats { stats, cleared, .. } => {
                if cleared {
                    let folder = self.dirs.media_cache_dir();
                    for message in self.conversations.values_mut().flat_map(|known| &mut known.messages) {
                        message.content.forget_files_in(&folder);
                    }
                    self.timeline_changed = true;
                    self.ask(Ask::LoadFiles);
                    self.toast(tr("Downloaded files deleted"));
                }
                self.storage = stats.or(self.storage.take());
                self.changes.side = true;
            }
            Event::DownloadFolderPicked(path) => {
                self.change_setting("download_folder", json!(path));
            }

            // Stickers and GIFs
            Event::Stickers { favorites, packs, recent, received, emojis } => {
                let asked = self.stickers.asked.take();
                let filling = self.stickers.filling.take();
                self.stickers = crate::app::Stickers { favorites, packs, recent, received, emojis, asked: None, filling };
                self.fill_pack();
                self.changes.side = true;
                if let Some(message) = asked {
                    self.tell_sticker(&message);
                }
            }
            Event::StickerPackPreview(Ok((pack, publisher))) => {
                let known = self.stickers.packs.iter().any(|known| known.name == pack.name);
                self.out.event("sticker_pack", json!({
                    "name": pack.name, "publisher": publisher, "dir": pack.dir, "stickers": pack.stickers, "known": known,
                }));
            }
            Event::StickerPackPreview(Err(error)) => self.fail(error),
            Event::Gifs { request, results, offset, .. } => {
                if request != self.gifs.request {
                    return;
                }
                self.gifs.waiting = false;
                match results {
                    Ok(page) => {
                        self.gifs.next = page.next_offset;
                        if offset == 0 {
                            self.gifs.found.clear();
                        }
                        for gif in page.gifs {
                            if !self.gifs.found.iter().any(|known| known.id == gif.id) {
                                self.gifs.found.push(gif);
                            }
                        }
                    }
                    Err(error) => {
                        self.gifs.error = if error.bad_key { "wrong key".into() } else { error.message };
                    }
                }
                self.changes.side = true;
            }
            Event::GifAnimated { id, path } => {
                if let Some(gif) = self.settings.gifs.iter_mut().find(|gif| gif.id == id) {
                    gif.animated.clone_from(&path);
                    self.changes.side = true;
                }
                if let Some(gif) = self.gifs.found.iter_mut().find(|gif| gif.id == id) {
                    gif.animated = path;
                    self.changes.side = true;
                }
            }

            // Status
            Event::Statuses(statuses) => {
                self.statuses = statuses;
                self.changes.chats = true;
                self.changes.side = true;
            }
            Event::StatusPosted { .. } => {
                self.toast(tr("Status update sent"));
                self.send(engine::backend::Command::LoadStatuses);
            }
            Event::StatusFailed { error, .. } => self.fail(error),

            // Calls
            Event::Call(update) => self.call_changed(*update),
            Event::PhoneOnlyCall(update) => self.phone_only_call(&update),
            Event::CallDevices(devices) => {
                self.devices = *devices;
                self.changes.side = true;
            }
            Event::CallLog { entries, .. } => {
                self.call_log = entries;
                self.changes.chats = true;
                self.changes.side = true;
            }
            Event::CallVideo { local, remote, from } => self.call_picture(local, remote, from),

            // Groups and new contacts
            Event::InvitePreview { target, result } => {
                let Some(pane) = self.pane_invited(&target) else { return };
                self.changes.side = true;
                self.in_pane(pane, |app| {
                    if let Some(invite) = &mut app.invite {
                        match result {
                            Ok(found) => invite.found = Some(found),
                            Err(error) => invite.error = error,
                        }
                    }
                });
            }
            Event::InviteJoined { target, result } => {
                let Some(pane) = self.pane_invited(&target) else { return };
                self.changes.side = true;
                self.in_pane(pane, |app| match result {
                    Ok((chat, waiting)) => {
                        app.invite = None;
                        if waiting {
                            app.toast(tr("Request sent. An admin has to approve it before you can join"));
                        } else {
                            app.open_chat(chat, None);
                        }
                    }
                    Err(error) => {
                        if let Some(invite) = &mut app.invite {
                            invite.joining = false;
                            invite.error = error;
                        }
                    }
                });
            }
            Event::GroupInviteLink { chat, reset, result } => match result {
                Ok(link) => {
                    self.in_every_pane(|app| {
                        if let Some(info) = app.info.as_mut().filter(|info| info.chat == chat) {
                            info.invite_link = link.as_str().to_owned();
                            app.changes.side = true;
                        }
                    });
                    if reset {
                        self.toast(tr("Invite link reset"));
                    }
                }
                Err(error) => self.fail(error.link_message(locale())),
            },
            Event::GroupMembersAdded { chat, result } => match result {
                Ok(added) => {
                    if self.more.share_with_new.remove(&chat) && !added.added.is_empty() {
                        self.ask(engine::more::Ask::ShareHistory { chat, people: added.added.clone() });
                    }
                    let refused: Vec<_> =
                        added.refused.iter().map(|(id, why)| (self.person(id, None), *why)).collect();
                    for text in group_admin::refused_messages(locale(), &refused) {
                        self.fail(text);
                    }
                    if !added.added.is_empty() {
                        self.toast(tr("Members added"));
                    }
                }
                Err(error) => {
                    self.more.share_with_new.remove(&chat);
                    self.fail(error.message(locale()));
                }
            },
            Event::GroupPermissionSaved { result, .. } => {
                if let Err(error) = result {
                    self.fail(error.message(locale()));
                }
            }
            Event::GroupMemberChanged { member, change, result, .. } => match result {
                Ok(()) => {
                    let name = self.person(&member, None);
                    self.toast(group_admin::changed_message(locale(), change, &name));
                }
                Err(error) => self.fail(error.message(locale())),
            },
            Event::GroupCreated { result, .. } => match result {
                Ok(created) => {
                    let unadded: Vec<_> = created.unadded.iter().map(|id| self.person(id, None)).collect();
                    if !unadded.is_empty() {
                        self.toast(new_group::unadded_message(locale(), &unadded));
                    }
                    self.out.event("group", json!({ "chat": created.chat }));
                    self.open_chat(created.chat, None);
                }
                Err(error) => self.out.event("group", json!({ "error": error.message(locale()) })),
            },
            Event::NewGroupPicture(result) => match result {
                Ok(path) => self.out.event("group_picture", json!({ "path": path })),
                Err(error) => self.fail(error),
            },
            Event::ContactFailed { error, .. } => {
                self.out.event("contact", json!({ "error": engine::i18n::told(locale(), &error) }))
            }
            Event::ContactReady { id, name, .. } => {
                if let Some(name) = name.filter(|_| self.chat(&id).is_none()) {
                    self.chats.push(Chat::new(id.clone(), name));
                    self.index_chats();
                }
                self.out.event("contact", json!({ "chat": id }));
                if !std::mem::take(&mut self.more.stay) {
                    self.open_chat(id, None);
                }
                if let Some(words) = self.more.words.take() {
                    self.out.event("insert", json!({ "text": words }));
                }
            }

            // Privacy
            Event::AccountPrivacy { values, failed } => {
                self.privacy.apply_fetch(values, failed);
                self.changes.side = true;
            }
            Event::ReceiptsPrivacy { disabled } if self.receipts_off != disabled => {
                self.receipts_off = disabled;
                self.changes.chats = true;
                self.in_every_pane(|app| app.timeline_changed = true);
            }
            Event::AccountPrivacySaved { kind } => {
                self.privacy.finish_set(kind);
                self.changes.side = true;
            }
            Event::AccountPrivacyFailed { kind } => {
                self.privacy.fail_set(kind);
                self.changes.side = true;
                self.fail(tr("The setting could not be saved"));
            }

            Event::More(tell) => self.told(tell),
            Event::ChatExportProgress { request, counts } => {
                if let Some((_, view)) = self.exporting.as_mut().filter(|(known, _)| *known == request) {
                    view["messages"] = json!(counts.messages);
                    view["files"] = json!(counts.files);
                    self.changes.side = true;
                }
            }
            Event::ChatExportFinished { request, result } => {
                self.exported(request, result.map(|done| done.map(|(path, _)| path)));
            }
            Event::Labels(lists) => {
                self.more.lists = lists;
                self.changes.side = true;
                self.changes.chats = true;
            }
            Event::PinLimit(limit) => {
                self.more.pin_limit = limit;
                self.changes.side = true;
            }
            Event::EditRefused { chat, id, text } => {
                self.in_pane_of(&chat, |app| app.edit(&id, Some(&text)));
            }
            Event::ArchiveFailed { failure, .. } => log::warn!("archiving a chat failed: {failure:?}"),
            Event::Info(text) => self.toast(text),
            Event::Error(text) => self.fail(text),
            _ => {}
        }
    }

    fn changed_everywhere(&mut self) {
        self.changes.chats = true;
        self.changes.side = true;
        self.timeline_changed = true;
    }

    fn link_changed(&mut self, status: LinkStatus) {
        match &status {
            LinkStatus::Connected => {
                self.linked = true;
                for message in self.conversations.values_mut().flat_map(|known| &mut known.messages) {
                    if let Content::Poll { state, .. } = &mut message.content {
                        state.refresh_needed = true;
                        state.refreshing = false;
                    }
                    // What failed without a connection is worth another try
                    if !self.lost.contains_key(&message.id)
                        && let Some(media) = message.content.media_mut()
                        && matches!(media.state, MediaState::Failed(_))
                    {
                        media.state = MediaState::Idle;
                        self.timeline_changed = true;
                    }
                }
                self.in_every_pane(|app| {
                    if let Some(chat) = app.open_chat.clone() {
                        app.ensure_loaded(&chat);
                    }
                });
                for ask in [Ask::LoadAccount, Ask::LoadUsername, Ask::LoadLimits] {
                    self.ask(ask);
                }
            }
            LinkStatus::Unlinked { .. } => self.linked = false,
            LinkStatus::LoggedOut => {
                self.linked = false;
                if !self.out.shown() && self.settings.notifications {
                    // Nobody would notice otherwise
                    let view = json!({
                        "chat": "", "message": "", "title": self.out.label, "tone": "none", "reply": false,
                        "body": tr("This account was unlinked on your phone"),
                    });
                    self.out.event("notify", view);
                }
                let kept = self.more.chats_kept;
                self.forget_account();
                self.fail(if kept {
                    tr("This device was unlinked from your phone, but its chats could not be deleted from this computer")
                } else {
                    tr("This device was unlinked from your phone")
                });
            }
            LinkStatus::Failed(error) if !error.contains("keyring") => self.fail(error.clone()),
            _ => {}
        }
        self.link = status;
        self.changes.side = true;
    }

    /// Nothing of an account stays after it was unlinked.
    fn forget_account(&mut self) {
        self.forget_codes();
        self.unseen.clear();
        self.chats.clear();
        self.chat_index.clear();
        self.contacts.clear();
        self.communities.clear();
        self.conversations.clear();
        self.closed.clear();
        self.held.clear();
        self.avatars.clear();
        self.large_avatars.clear();
        self.presence.clear();
        self.typing.clear();
        self.blocklist = Default::default();
        self.drafts.clear();
        self.stars.clear();
        self.pins.clear();
        self.starred.clear();
        self.transcripts.clear();
        self.forget_waiting();
        self.statuses.clear();
        self.call_log.clear();
        self.search_hits.clear();
        self.privacy = Default::default();
        self.poll_voting.clear();
        self.interactive_sending.clear();
        self.more = Default::default();
        self.in_every_pane(|app| {
            app.chat_starred.clear();
            app.chat_search_hits.clear();
            app.open_chat = None;
            app.info = None;
            app.invite = None;
            app.divider = None;
        });
        (self.me, self.me_lid, self.me_name, self.me_about) = (None, None, None, None);
        crate::pictures::forget_all();
        self.changes.contacts = true;
        self.changed_everywhere();
    }

    fn chats_loaded(&mut self, chats: Vec<Chat>) {
        self.chats = chats;
        self.index_chats();
        self.find_unseen();
        self.in_every_pane(|app| {
            let Some(open) = app.open_chat.clone() else { return };
            if app.chat(&open).is_none_or(|chat| !app.may_stay(chat.locked)) {
                app.open_chat = None;
            } else {
                app.ensure_loaded(&open);
                app.read_if_seen(&open);
            }
        });
        self.changed_everywhere();
    }

    /// Whether a chat may stay open. No other window than the one with the list keeps a locked one.
    fn may_stay(&self, locked: bool) -> bool {
        !locked || self.pane == MAIN && self.may_show(true)
    }

    fn pane_invited(&mut self, target: &InviteTarget) -> Option<u64> {
        let InviteTarget::Link(code) = target else { return None };
        self.pane_where(|app| app.invite.as_ref().is_some_and(|invite| invite.code == *code))
    }

    fn chat_updated(&mut self, chat: Chat) {
        let id = chat.id.clone();
        let known = self.chat(&id);
        if chat.unread == 0 && known.is_some_and(|known| known.unread > 0) {
            // Read on the phone
            self.out.event("notify_close", json!({ "chat": id }));
        }
        let locked = chat.locked;
        match self.chat_mut(&id) {
            Some(known) => *known = chat,
            None => {
                self.chats.push(chat);
                self.index_chats();
            }
        }
        self.in_pane_of(&id, |app| {
            if !app.may_stay(locked) {
                app.open_chat = None;
                app.timeline_changed = true;
            }
            app.read_if_seen(&id);
        });
        self.changes.chats = true;
        self.changes.side = true;
    }

    fn message_updated(&mut self, message: Message) {
        self.words_came(&message);
        if matches!(message.content, Content::Revoked) {
            self.stop_transcribing(&message.id);
            self.kept_gone(&message.chat, Some(&message.id));
            if let Some(stars) = self.stars.get_mut(&message.chat) {
                stars.remove(&message.id);
            }
            let others = self.views.iter_mut().map(|view| &mut view.chat_starred);
            for list in [&mut self.starred, &mut self.chat_starred].into_iter().chain(others) {
                list.retain(|star| star.message.id != message.id || star.message.chat != message.chat);
            }
            if let Some(pins) = self.pins.get_mut(&message.chat) {
                pins.retain(|pin| pin.id != message.id);
            }
        }
        let others = self.views.iter_mut().flat_map(|view| &mut view.chat_starred);
        for star in self.starred.iter_mut().chain(&mut self.chat_starred).chain(others) {
            if star.message.id == message.id && star.message.chat == message.chat {
                star.message = message.clone();
            }
        }
        // The details of a chat and the library only care for a better picture
        let others = self.views.iter_mut().filter_map(|view| view.info.as_mut());
        for shared in self.info.iter_mut().chain(others).filter_map(|info| info.shared.as_mut()) {
            if let Some(known) = shared.media.iter_mut().find(|known| known.id == message.id && known.chat == message.chat)
                && known.thumbnail != message.thumbnail
            {
                known.thumbnail.clone_from(&message.thumbnail);
                self.changes.side = true;
            }
        }
        let library = &mut self.media.library.messages;
        if let Some(known) = library.iter_mut().find(|known| known.id == message.id && known.chat == message.chat)
            && known.thumbnail != message.thumbnail
        {
            known.thumbnail.clone_from(&message.thumbnail);
            self.tell_library();
        }
        if let Some(conversation) = self.conversations.get_mut(&message.chat).filter(|known| !known.keeps(&message)) {
            let sort = match conversation.get_mut(&message.id) {
                Some(known) => {
                    // The server's time may differ from ours
                    let moved = known.timestamp != message.timestamp;
                    crate::timeline::replace(known, message);
                    moved
                }
                None => false,
            };
            if sort {
                conversation.sort();
            }
            self.timeline_changed = true;
        }
    }

    fn message_deleted(&mut self, chat: &str, id: &str) {
        self.stop_transcribing(id);
        self.kept_gone(chat, Some(id));
        if let Some(conversation) = self.conversations.get_mut(chat) {
            conversation.messages.retain(|message| message.id != id);
        }
        if let Some(pins) = self.pins.get_mut(chat) {
            pins.retain(|pin| pin.id != id);
        }
        if let Some(stars) = self.stars.get_mut(chat) {
            stars.remove(id);
        }
        let others = self.views.iter_mut().map(|view| &mut view.chat_starred);
        for list in [&mut self.starred, &mut self.chat_starred].into_iter().chain(others) {
            list.retain(|star| star.message.id != id || star.message.chat != chat);
        }
        self.changes.side = true;
        self.timeline_changed = true;
    }

    /// The clip of a photo or the sound of a sticker
    pub(crate) fn change_motion(&mut self, chat: &str, id: &str, change: impl FnOnce(&mut engine::model::Motion)) {
        let message = self.conversations.get_mut(chat).and_then(|conversation| conversation.get_mut(id));
        if let Some(Content::Image { motion: Some(motion), .. } | Content::Sticker { audio: Some(motion), .. }) =
            message.map(|message| &mut message.content)
        {
            change(motion);
            self.timeline_changed = true;
        }
    }

    /// The phone was asked for a file that WhatsApp's servers do not have any more.
    pub(crate) fn asking_phone(&mut self, id: &str) {
        self.downloads.remove(id);
        for message in self.conversations.values_mut().filter_map(|known| known.get_mut(id)) {
            if let Some(media) = message.content.media_mut().filter(|media| media.state == MediaState::Downloading) {
                media.state = MediaState::Asking;
            }
        }
        self.tell_every_pane("file", &json!({ "message": id, "asking": true }));
        self.timeline_changed = true;
    }

    fn file_arrived(&mut self, chat: &str, id: &str, card: Option<usize>, result: Result<PathBuf, String>) {
        self.downloads.remove(id);
        let result = result.map_err(|error| {
            // What the library writes about a server helps nobody in the window
            if error.contains("MediaFailure") {
                log::warn!("a file could not be downloaded: {error}");
                return tr("The file could not be downloaded. Check the connection and try again").into();
            }
            error
        });
        let clicked = self.clicked.remove(id);
        match &result {
            Err(error) => {
                if error.contains("phone") {
                    self.lost.insert(id.to_owned(), (Instant::now(), error.clone()));
                }
                let speaks = self.speech.progress(id).is_some();
                self.voice_lost(id);
                if clicked && !speaks {
                    self.fail(error.clone());
                }
            }
            Ok(_) => {
                self.lost.remove(id);
            }
        }
        let put = |media: &mut Media| match &result {
            Ok(path) => {
                media.path = Some(path.clone());
                media.state = MediaState::Idle;
            }
            Err(error) => media.state = MediaState::Failed(error.clone()),
        };
        if let Some(media) = self
            .conversations
            .get_mut(chat)
            .and_then(|conversation| conversation.get_mut(id))
            .and_then(|message| message.content.media_at_mut(card))
        {
            put(media);
        }
        let others = self.views.iter_mut().filter_map(|view| view.info.as_mut());
        let shared = self.info.iter_mut().chain(others).filter_map(|info| info.shared.as_mut());
        for shared in shared.filter(|shared| shared.chat == chat) {
            if let Some(row) = shared.media.iter_mut().chain(&mut shared.docs).find(|row| row.id == id)
                && let Some(media) = row.content.media_at_mut(card)
            {
                put(media);
                self.changes.side = true;
            }
        }
        if card.is_none() {
            self.library_file(id, result.as_ref().ok());
            if let (Some((_, seen)), Ok(path)) = (self.media.seen.get_mut(id), &result) {
                *seen = Some(path.clone());
            }
        }
        match &result {
            Ok(path) => {
                self.tell_every_pane("file", &json!({ "message": id, "path": path }));
                self.voice_arrived(id);
                self.trim_files(false);
            }
            Err(error) if card.is_none() => self.tell_every_pane("file", &json!({ "message": id, "error": error })),
            Err(_) => {}
        }
        self.speech_file(id, result.as_deref());
        self.timeline_changed = true;
    }

    fn refused(
        &mut self,
        chat: &str,
        reply: Option<engine::model::ReplyTarget>,
        unsent: Unsent,
        reason: Refusal,
    ) {
        self.fail(match reason {
            Refusal::Blocked => tr("Unblock this contact to send messages"),
            Refusal::Offline => tr("Not connected. Your message was not sent"),
            Refusal::QuoteUnavailable => tr("The message you reply to is not available anymore"),
            Refusal::UnsupportedViewOnce => tr("Only photos and MP4 videos can be sent as view once"),
        });
        match unsent {
            Unsent::Text(text) => self.restore(chat, &text, reply.as_ref()),
            Unsent::Voice(samples) => self.voice.keep(samples),
            Unsent::Files { paths, documents, caption, .. } => {
                let files = json!({ "chat": chat, "paths": paths, "documents": documents, "caption": caption });
                self.tell_pane_of(chat, "files", &files);
            }
            _ => {}
        }
        self.changes.side = true;
    }

    /// Whether a message in a group is meant for us in particular.
    fn addresses_us(&self, message: &Message) -> bool {
        let ours = self.our_ids();
        message.mentions.iter().any(|mention| engine::mentions::names_us(mention, &ours))
            || message.quoted.as_ref().is_some_and(|quoted| self.is_me(&quoted.sender))
    }

    fn notify(&mut self, id: &str, message: &Message) {
        if util::now() - message.timestamp > FRESH {
            return;
        }
        if is_closed(message) {
            return self.wait_for_words(id, message);
        }
        self.notify_with(id, message, self.plain(message));
    }

    pub(crate) fn notify_with(&mut self, id: &str, message: &Message, mut body: String) {
        let Some(chat) = self.chat(id) else { return };
        let now = util::now();
        let for_us = chat.is_group() && self.addresses_us(message);
        // An archived group speaks up only for us, as on the phone
        let quiet = chat.archived && !for_us || chat.locked || chat.unread == 0;
        let reading = self.sees(id);
        let group = chat.is_group();
        let wanted = self.settings.notifications && !self.quiet_now() && (!group || for_us || self.settings.notify_groups);
        if quiet || reading || (chat.muted(now) && !for_us) || !wanted {
            return;
        }
        if group && self.settings.calm_groups {
            let told = self.more.announced.get(id).copied().unwrap_or_default();
            if !for_us && now - told < CALM {
                return;
            }
            self.more.announced.insert(id.to_owned(), now);
        }
        if group {
            body = format!("{}: {body}", self.short(&message.sender, message.sender_name.as_deref()));
        }
        self.announce(id, &message.id, &message.sender, body, tr("New message"), true);
    }

    /// Somebody reacted to a message of ours.
    pub(crate) fn notify_reaction(&mut self, value: &serde_json::Value) {
        let word = |key: &str| value[key].as_str().unwrap_or_default();
        let (id, message, sender, emoji) = (word("chat"), word("id"), word("sender"), word("emoji"));
        let Some(chat) = self.chat(id) else { return };
        let now = util::now();
        let late = now - value["at"].as_i64().unwrap_or_default() > FRESH;
        let reading = self.sees(id);
        let wanted = self.settings.notifications && self.settings.notify_reactions && !self.quiet_now();
        if late || reading || !wanted || chat.archived || chat.locked || chat.muted(now) || emoji.is_empty() {
            return;
        }
        let group = chat.is_group();
        let ours = self.conversations.get(id).and_then(|known| known.get(message)).map(|message| self.plain(message));
        let mut body = match ours.filter(|text| !text.is_empty()) {
            Some(text) => say!("Reacted {emoji} to: “{text}”", emoji, text),
            None => say!("Reacted {emoji} to your message", emoji),
        };
        if group {
            body = format!("{}: {body}", self.short(sender, None));
        }
        self.announce(id, message, sender, body, tr("New reaction"), false);
    }

    /// Shows a notification with the sound of the chat. Without previews it only says `what` happened. Nobody can react to
    /// what they have not seen.
    fn announce(&mut self, id: &str, message: &str, sender: &str, body: String, what: &str, react: bool) {
        let Some(chat) = self.chat(id) else { return };
        let title = self.title(chat);
        let group = chat.is_group();
        let picture = [id, sender].into_iter().find_map(|id| {
            let file = self.dirs.avatar_file(id, false);
            file.metadata().is_ok_and(|metadata| metadata.len() > 0).then_some(file)
        });
        let usual = if group { &self.settings.group_tone } else { &self.settings.message_tone };
        let tone = self.settings.tones.get(id).unwrap_or(usual);
        let private = !self.settings.previews || self.locks.app;
        let emoji = Some(&self.settings.quick_reaction).filter(|emoji| react && !private && !emoji.is_empty() && !chat.is_channel());
        let buttons: Vec<_> = emoji.map(|emoji| json!({ "name": "react", "text": emoji })).into_iter().collect();
        self.out.event(
            "notify",
            json!({
                "chat": id,
                "message": message,
                "title": if private { "WhatsLight".into() } else { title },
                "body": if private { what.to_owned() } else { body },
                "picture": picture.filter(|_| !private),
                "tone": tone,
                "reply": !private && self.chat(id).is_some_and(Chat::can_send),
                "buttons": buttons,
            }),
        );
    }

    pub(crate) fn set_privacy(&mut self, kind: &str, choice: &str) {
        let Some(kind) = PrivacyKind::ALL.into_iter().find(|known| known.wire_name() == kind) else { return };
        let Some(choice) = kind.choices().iter().copied().find(|known| format!("{known:?}") == choice) else { return };
        if self.privacy.begin_set(kind, choice) {
            self.changes.side = true;
            self.send(engine::backend::Command::SetAccountPrivacy { kind, choice });
        }
    }
}
