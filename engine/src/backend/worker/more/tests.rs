use super::super::receipt_tests::worker;
use super::*;
use crate::more::{Answer, Notice};

const PEER: &str = "15550001111@s.whatsapp.net";
const GROUP: &str = "120363000000000001@g.us";

fn message(chat: &str, id: &str, from_me: bool, status: Delivery, content: Content) -> Message {
    Message {
        id: id.into(),
        chat: chat.into(),
        sender: if from_me { "me".into() } else { PEER.into() },
        sender_name: None,
        from_me,
        timestamp: 100,
        history_order: None,
        content,
        status,
        delivered_at: None,
        read_at: None,
        quoted: None,
        reactions: Vec::new(),
        edited: false,
        mentions: Vec::new(),
        forwarded: false,
        thumbnail: None,
    }
}

fn told(events: &std::sync::mpsc::Receiver<Event>) -> Vec<Tell> {
    events.try_iter().filter_map(|event| if let Event::More(tell) = event { Some(tell) } else { None }).collect()
}

#[test]
fn a_failed_message_waits_again_after_a_retry() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    let raw = wa::Message::text("hello").encode_to_vec();
    let row = message(PEER, "m", true, Delivery::Failed, Content::text("hello"));
    worker.archive.insert_message(&row, Some(&raw)).unwrap();
    worker.handle_more(Ask::Retry { chat: PEER.into(), id: "m".into() });
    assert_eq!(worker.archive.message(PEER, "m").unwrap().unwrap().status, Delivery::Pending);
    assert_eq!(worker.archive.outbox().unwrap().len(), 1);
    // Still on its way, so asking twice changes nothing
    worker.handle_more(Ask::Retry { chat: PEER.into(), id: "m".into() });
    assert_eq!(worker.archive.outbox().unwrap().len(), 1);
}

#[test]
fn a_sticker_that_was_never_uploaded_does_not_go_out_without_its_picture() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    let mut raw = wa::Message::default();
    raw.sticker_message = MessageField::some(wa::message::StickerMessage::default());
    let row = message(PEER, "s", true, Delivery::Failed, Content::text("a sticker"));
    worker.archive.insert_message(&row, Some(&raw.encode_to_vec())).unwrap();
    worker.handle_more(Ask::Retry { chat: PEER.into(), id: "s".into() });
    // Without a connection it stays as it is
    assert_eq!(worker.archive.message(PEER, "s").unwrap().unwrap().status, Delivery::Failed);
    assert!(worker.archive.outbox().unwrap().is_empty());
    assert!(events.try_iter().any(|event| format!("{event:?}").contains("Not connected")));
}

#[test]
fn an_invitation_to_a_group_keeps_what_its_card_shows() {
    let (worker, _events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    let mut invite = wa::message::GroupInviteMessage::default();
    invite.group_jid = Some("120363000000000098@g.us".into());
    invite.group_name = Some("Poetry nights".into());
    invite.invite_code = Some("AbCdEf".into());
    invite.invite_expiration = Some(crate::util::now() + 60);
    let content = super::super::group_invites::content(&invite);
    let mut raw = wa::Message::default();
    raw.group_invite_message = MessageField::some(invite);
    let row = message(PEER, "i", false, Delivery::Read, content);
    worker.archive.insert_message(&row, Some(&raw.encode_to_vec())).unwrap();
    let details = worker.details_of(std::slice::from_ref(&row));
    assert_eq!(details[0].1["invite"]["code"], "AbCdEf");
    // The list of chats says what it is, not only what the group is called
    let last = worker.archive.chat(PEER).unwrap().unwrap().last.unwrap();
    assert_eq!((last.full.as_str(), last.labelled), ("Group invite: Poetry nights", true));
}

fn picture(caption: Option<&str>) -> (Message, Vec<u8>) {
    let content: Content = serde_json::from_value(serde_json::json!({
        "kind": "image", "caption": caption, "media": { "mime": "image/jpeg", "size": 1, "width": 2, "height": 2, "path": null },
    }))
    .unwrap();
    let mut image = wa::message::ImageMessage::default();
    image.caption = caption.map(str::to_owned);
    let mut raw = wa::Message::default();
    raw.image_message = MessageField::some(image);
    (message(PEER, "part", true, Delivery::Pending, content), raw.encode_to_vec())
}

#[test]
fn a_picture_of_an_album_is_stored_plain_and_sent_wrapped() {
    let (mut row, raw) = picture(Some("one"));
    let album = super::sending::Album::default();
    // Without an answer from WhatsApp it stays a picture of its own
    assert_eq!(super::sending::join_album(&mut row, raw.clone(), Some(&album)), raw);
    let mut key = wa::MessageKey::default();
    key.id = Some("ALBUM".into());
    album.set(key).unwrap();
    let stored = super::sending::join_album(&mut row, raw, Some(&album));
    assert_eq!(row.content.media().unwrap().album.as_deref(), Some("ALBUM"));
    let stored = wa::Message::decode_from_slice(&stored).unwrap();
    assert!(stored.image_message.is_set());
    let sent = super::sending::as_sent(stored);
    assert!(!sent.image_message.is_set());
    let inner = sent.associated_child_message.as_option().and_then(|child| child.message.as_option()).unwrap();
    assert_eq!(inner.image_message.as_option().unwrap().caption.as_deref(), Some("one"));
    let context = sent.message_context_info.as_option().unwrap();
    let parent = context.message_association.as_option().unwrap().parent_message_key.as_option().unwrap();
    assert_eq!(parent.id.as_deref(), Some("ALBUM"));
    // A second time changes nothing, for a message that goes out again
    assert_eq!(super::sending::as_sent(sent.clone()), sent);
}

#[test]
fn a_plain_picture_is_sent_as_it_is() {
    let (_, raw) = picture(None);
    let plain = wa::Message::decode_from_slice(&raw).unwrap();
    assert_eq!(super::sending::as_sent(plain.clone()), plain);
}

#[test]
fn files_come_back_when_they_cannot_go_out() {
    let (mut worker, events, _inbox, _wa) = worker();
    let file = |name: &str, caption: Option<&str>| crate::more::SetFile {
        path: name.into(),
        caption: caption.map(str::to_owned),
        mentions: Vec::new(),
        gif: false,
        note: false,
    };
    worker.handle_more(Ask::SendSet(Box::new(crate::more::FileSet {
        chat: PEER.into(),
        files: vec![file("/a.jpg", None), file("/b.jpg", Some("second"))],
        documents: false,
        view_once: true,
        quoting: None,
    })));
    let refused: Vec<_> = events
        .try_iter()
        .filter_map(|event| match event {
            Event::SendRefused { unsent: Unsent::Files { paths, caption, view_once, .. }, .. } => Some((paths.len(), caption, view_once)),
            _ => None,
        })
        .collect();
    assert_eq!(refused, [(2, Some("second".to_owned()), true)]);
}

#[test]
fn a_refused_message_leaves_the_waiting_list() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    worker.archive.insert_message(&message(PEER, "m", true, Delivery::Pending, Content::text("x")), None).unwrap();
    worker.archive.put_outbox(PEER, "m", None).unwrap();
    assert!(!worker.outbox_settled(PEER, "m", true));
    assert!(worker.archive.outbox().unwrap().is_empty());
}

#[test]
fn an_answer_to_an_event_is_read_and_shown() {
    use wa::message::event_response_message::EventResponseType;
    let (mut worker, events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    let secret = [7_u8; 32];
    let mut original = wa::Message::default();
    let mut context = wa::MessageContextInfo::default();
    context.message_secret = Some(secret.to_vec());
    original.message_context_info = MessageField::some(context);
    let mut event = wa::message::EventMessage::default();
    event.name = Some("Lunch".into());
    event.start_time = Some(1_800_000_000);
    original.event_message = MessageField::some(event);
    let row = message(PEER, "event", false, Delivery::None, classify(&original).unwrap());
    worker.archive.insert_message(&row, Some(&original.encode_to_vec())).unwrap();
    worker.archive.put_event_creator(PEER, "event", PEER).unwrap();

    let mut answer = wa::message::EventResponseMessage::default();
    answer.response = Some(EventResponseType::GOING);
    answer.timestamp_ms = Some(5);
    answer.extra_guest_count = Some(2);
    let key = whatsapp_rust::MessageSecret::from_bytes(secret);
    let (payload, iv) =
        whatsapp_rust::wacore::event::encrypt_event_response_with_secret(&answer, &key, "event", PEER, PEER).unwrap();
    let mut key = wa::MessageKey::default();
    key.id = Some("event".into());
    let mut sealed = wa::message::EncEventResponseMessage::default();
    sealed.event_creation_message_key = MessageField::some(key);
    sealed.enc_payload = Some(payload.to_vec());
    sealed.enc_iv = Some(iv.to_vec());
    let mut reply = wa::Message::default();
    reply.enc_event_response_message = MessageField::some(sealed);
    let mut info = MessageInfo::default();
    info.source.sender = PEER.parse().unwrap();
    assert!(worker.more_message(PEER, PEER, false, &reply, &info));

    let answers = worker.archive.event_answers(PEER, "event").unwrap();
    assert_eq!((answers[0].answer, answers[0].guests), (Answer::Going, 2));
    let details = told(&events).into_iter().find_map(|tell| if let Tell::Details(all) = tell { Some(all) } else { None });
    let (id, shown) = details.unwrap().remove(0);
    assert_eq!(id, "event");
    assert_eq!(shown["event"]["name"], "Lunch");
    assert_eq!(shown["event"]["answers"][0]["guests"], 2);
}

#[test]
fn the_history_tells_who_was_added() {
    use wa::web_message_info::StubType;
    let mut info = wa::WebMessageInfo::default();
    info.message_stub_type = Some(StubType::GROUP_PARTICIPANT_ADD);
    info.message_stub_parameters = vec!["1@s.whatsapp.net".into(), r#"{"id":"2@lid","phoneNumber":"3"}"#.into()];
    info.message_timestamp = Some(9);
    let notice = notice_from_history(&info, "n", Some(PEER.into())).unwrap();
    assert_eq!((notice.kind.as_str(), notice.at, notice.who.as_str()), ("add", 9, PEER));
    assert_eq!(notice.whom, ["1@s.whatsapp.net", "2@lid"]);
    info.message_stub_type = Some(StubType::CIPHERTEXT);
    assert!(notice_from_history(&info, "n", None).is_none());
}

#[test]
fn a_comment_answers_its_announcement() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(GROUP, "Announcements").unwrap();
    let original = wa::Message::text("The path is closed");
    let row = message(GROUP, "news", false, Delivery::None, Content::text("The path is closed"));
    worker.archive.insert_message(&row, Some(&original.encode_to_vec())).unwrap();
    let mut target = wa::MessageKey::default();
    target.id = Some("news".into());
    target.participant = Some(PEER.into());
    let mut info = MessageInfo::default();
    info.id = "comment".to_owned().into();
    info.source.chat = GROUP.parse().unwrap();
    info.source.sender = PEER.parse().unwrap();
    info.source.is_group = true;
    let mut said = wa::Message::default();
    said.conversation = Some("Also for bikes?".into());
    let comment = worker.comment(&said, &info, &target);
    worker.ingest(&Arc::new(comment), &info);
    let filed = worker.archive.message(GROUP, "comment").unwrap().expect("filed");
    assert_eq!(filed.content.summary(), "Also for bikes?");
    let quoted = filed.quoted.expect("quotes the announcement");
    assert_eq!((quoted.id.as_str(), quoted.sender.as_str(), quoted.summary.as_str()), ("news", PEER, "The path is closed"));

    worker.commented(GROUP, "news", "Thanks", "mine");
    let mine = worker.archive.message(GROUP, "mine").unwrap().expect("filed");
    assert!(mine.from_me);
    assert_eq!(mine.quoted.expect("quotes it too").id, "news");
}

#[test]
fn passed_on_messages_leave_a_notice() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(GROUP, "Fixture").unwrap();
    let mut facts = wa::message::MessageHistoryMetadata::default();
    facts.history_receivers = vec!["2@s.whatsapp.net".into()];
    let mut notice = wa::message::MessageHistoryNotice::default();
    notice.message_history_metadata = MessageField::some(facts);
    let mut message = wa::Message::default();
    message.message_history_notice = MessageField::some(notice);
    let mut info = MessageInfo::default();
    info.id = "h".to_owned().into();
    info.source.chat = GROUP.parse().unwrap();
    info.source.sender = PEER.parse().unwrap();
    worker.history_shared(&message, &info);
    let filed = worker.archive.notices(GROUP).unwrap();
    assert_eq!((filed[0].kind.as_str(), filed[0].who.as_str()), ("history", PEER));
    assert_eq!(filed[0].whom, ["2@s.whatsapp.net"]);
}

#[test]
fn passed_on_messages_only_fill_the_time_before_us() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(GROUP, "Fixture").unwrap();
    let me = "15550009999@s.whatsapp.net".to_owned();
    worker.me_pn = Some(me.clone());
    let joined = Notice { id: "j".into(), at: 1000, kind: "add".into(), who: PEER.into(), whom: vec![me.clone()], ..Notice::default() };
    worker.archive.put_notice(GROUP, &joined).unwrap();
    let mut known = message(GROUP, "known", false, Delivery::None, Content::text("What I read"));
    known.timestamp = 500;
    worker.archive.insert_message(&known, None).unwrap();

    let passed = |group: &str, id: &str, author: &str, at: u64, message: wa::Message| {
        let mut key = wa::MessageKey::default();
        key.remote_jid = Some(group.into());
        key.from_me = Some(true);
        key.id = Some(id.into());
        key.participant = Some(author.into());
        let mut info = wa::WebMessageInfo::default();
        info.key = MessageField::some(key);
        info.message_timestamp = Some(at);
        info.message = MessageField::some(message);
        info
    };
    let mut revoke = wa::Message::default();
    let mut target = wa::MessageKey::default();
    target.id = Some("known".into());
    let mut protocol = wa::message::ProtocolMessage::default();
    protocol.r#type = Some(wa::message::protocol_message::Type::REVOKE);
    protocol.key = MessageField::some(target);
    revoke.protocol_message = MessageField::some(protocol);
    worker.file_passed_on(
        GROUP.into(),
        2000,
        vec![
            passed(GROUP, "old", PEER, 900, wa::Message::text("Before you came")),
            passed(GROUP, "known", PEER, 500, wa::Message::text("Something else")),
            passed(GROUP, "later", PEER, 1500, wa::Message::text("Never written")),
            passed(GROUP, "mine", &me, 900, wa::Message::text("Not mine")),
            passed("120363000000000002@g.us", "other", PEER, 900, wa::Message::text("Another group")),
            passed(GROUP, "gone", PEER, 900, revoke),
        ],
    );
    let filed = worker.archive.messages(GROUP, None, 50).unwrap();
    let filed: Vec<_> = filed.iter().map(|one| (one.id.as_str(), one.from_me, one.content.summary())).collect();
    assert_eq!(filed, [("known", false, "What I read".into()), ("old", false, "Before you came".into())]);
    let shown = events.try_iter().any(|event| matches!(event, Event::Messages { messages, older: false, .. } if messages.len() == 2));
    assert!(shown, "an open chat shows them");
}

#[test]
fn notices_come_with_the_chat() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(GROUP, "Fixture").unwrap();
    let notice = Notice { id: "n".into(), at: 1, kind: "subject".into(), text: "New".into(), ..Notice::default() };
    worker.history_notices(GROUP, vec![notice.clone()]);
    worker.history_notices(GROUP, vec![notice.clone()]);
    let shown: Vec<_> = told(&events)
        .into_iter()
        .filter_map(|tell| if let Tell::Notices { items, all, .. } = tell { Some((items, all)) } else { None })
        .collect();
    assert_eq!(shown, [(vec![notice], true)]);
}

#[test]
fn a_list_from_the_phone_is_shown_here() {
    use whatsapp_rust::types::events::{AppStateSyncOrigin, Event as Wa, LabelAssociationUpdate, LabelEditUpdate};
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    let now = whatsapp_rust::wacore::time::from_secs(5).unwrap();
    let edit = |id: &str, name: &str, kind, deleted| {
        let mut action = wa::sync_action_value::LabelEditAction::default();
        action.name = Some(name.into());
        action.r#type = Some(kind);
        action.deleted = Some(deleted);
        let update = LabelEditUpdate::builder().label_id(id.into()).timestamp(now).action(Box::new(action));
        Wa::LabelEditUpdate(update.sync_origin(AppStateSyncOrigin::Incremental).build())
    };
    use wa::sync_action_value::label_edit_action::ListType;
    worker.more_event(&edit("21", "Family", ListType::CUSTOM, false));
    worker.more_event(&edit("2", "Unread", ListType::UNREAD, false));
    let mut action = wa::sync_action_value::LabelAssociationAction::default();
    action.labeled = Some(true);
    let member = LabelAssociationUpdate::builder().label_id("21".into()).chat_jid(PEER.parse().unwrap());
    let member = member.timestamp(now).action(Box::new(action)).sync_origin(AppStateSyncOrigin::Incremental).build();
    worker.more_event(&Wa::LabelAssociationUpdate(member));
    let names: Vec<_> = worker.archive.labels().unwrap().into_iter().map(|label| label.name).collect();
    assert_eq!(names, ["Family"]);
    assert_eq!(worker.archive.list_members("21").unwrap(), [PEER]);
    worker.more_event(&edit("21", "Family", ListType::CUSTOM, true));
    assert!(worker.archive.labels().unwrap().is_empty());
}

#[test]
fn a_list_keeps_its_members_when_it_is_renamed() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    worker.archive.ensure_chat(GROUP, "Fixture").unwrap();
    worker.handle_more(Ask::SaveList { id: String::new(), name: " Choir ".into(), chats: vec![PEER.into()] });
    let id = worker.archive.labels().unwrap()[0].id.clone();
    assert_eq!(id, "21");
    let chats = vec![PEER.into(), GROUP.into()];
    worker.handle_more(Ask::SaveList { id: id.clone(), name: "Singers".into(), chats });
    worker.handle_more(Ask::PutInList { id: id.clone(), chat: PEER.into(), on: false });
    assert_eq!(worker.archive.labels().unwrap()[0].name, "Singers");
    assert_eq!(worker.archive.list_members(&id).unwrap(), [GROUP]);
}

#[test]
fn what_was_read_quietly_is_told_once_we_are_connected() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    for id in ["a", "b"] {
        worker.archive.insert_message(&message(PEER, id, false, Delivery::None, Content::text(id)), None).unwrap();
    }
    worker.archive.set_unread(PEER, 2).unwrap();
    // What nobody shall ever hear of is not noted
    worker.handle_more(Ask::ReadQuietly { chat: PEER.into(), noted: false });
    let known = worker.archive.chat(PEER).unwrap().unwrap();
    assert_eq!((known.unread, worker.archive.has_untold(PEER).unwrap()), (0, false));
    worker.archive.set_unread(PEER, 2).unwrap();
    worker.handle_more(Ask::ReadQuietly { chat: PEER.into(), noted: true });
    let known = worker.archive.chat(PEER).unwrap().unwrap();
    assert_eq!((known.unread, worker.archive.has_untold(PEER).unwrap()), (0, true));
    // Without a connection it stays noted, and nobody is told that it went out
    worker.handle_more(Ask::TellRead { chat: PEER.into() });
    assert!(worker.archive.has_untold(PEER).unwrap());
    let shown = events.try_iter().filter_map(|event| if let Event::ChatUpdated(chat) = event { Some(chat.untold) } else { None });
    assert_eq!(shown.last(), Some(true));
}

#[test]
fn a_message_somebody_deletes_is_kept_with_its_file() {
    use crate::model::MediaState;
    use wa::message::protocol_message::Type;
    // Not the number of the account in these tests
    const PEER: &str = "15550002222@s.whatsapp.net";
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    std::fs::create_dir_all(worker.dirs.media_cache_dir()).unwrap();
    let put = |worker: &Worker, id: &str, from_me: bool| {
        let file = worker.dirs.media_cache_dir().join(format!("{id}.jpg"));
        std::fs::write(&file, b"jpeg").unwrap();
        let (path, state) = (Some(file.clone()), MediaState::Idle);
        let media = crate::model::Media { mime: "image/jpeg".into(), size: 4, width: None, height: None, album: None, path, state };
        let content = Content::Image { caption: Some(id.into()), media, motion: None };
        worker.archive.insert_message(&message(PEER, id, from_me, Delivery::None, content), Some(b"keys")).unwrap();
        file
    };
    let delete = |worker: &mut Worker, id: &str, by_me: bool| {
        let mut key = wa::MessageKey::default();
        key.id = Some(id.into());
        let mut protocol = wa::message::ProtocolMessage::default();
        protocol.key = MessageField::some(key);
        protocol.r#type = Some(Type::REVOKE);
        let mut gone = wa::Message::default();
        gone.protocol_message = MessageField::some(protocol);
        let mut info = MessageInfo { id: format!("no-{id}").into(), ..Default::default() };
        info.timestamp = whatsapp_rust::wacore::time::from_secs(200).unwrap();
        info.source.chat = PEER.parse().unwrap();
        info.source.sender = PEER.parse().unwrap();
        info.source.is_from_me = by_me;
        worker.ingest(&Arc::new(gone), &info);
        let row = worker.archive.message(PEER, id).unwrap().unwrap();
        assert_eq!(row.content, Content::Revoked);
    };

    // Not unless somebody wants it
    let file = put(&worker, "before", false);
    delete(&mut worker, "before", false);
    assert!(!file.exists());

    worker.handle_more(Ask::KeepDeleted { on: true });
    let theirs = put(&worker, "theirs", false);
    delete(&mut worker, "theirs", false);
    assert!(theirs.exists());
    let list = told(&events).into_iter().filter_map(|tell| if let Tell::Deleted(list) = tell { Some(list) } else { None }).last();
    assert_eq!(list.unwrap(), [(PEER.to_owned(), "theirs".to_owned(), 200)]);
    worker.handle_more(Ask::ShowDeleted { chat: PEER.into(), id: "theirs".into() });
    let shown = told(&events).into_iter().find_map(|tell| if let Tell::ShowDeleted(message) = tell { Some(message) } else { None });
    assert_eq!(shown.unwrap().content.media().unwrap().path.as_ref(), Some(&theirs));

    // What we take back ourselves is gone
    let mine = put(&worker, "mine", true);
    delete(&mut worker, "mine", true);
    assert!(!mine.exists());
    assert_eq!(worker.archive.deleted_messages().unwrap().len(), 1);
}

#[test]
fn reminders_and_tags_come_back_as_they_are_kept() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    worker.archive.insert_message(&message(PEER, "a", false, Delivery::None, Content::text("The address?")), None).unwrap();
    worker.handle_more(Ask::Remind { chat: PEER.into(), id: "a".into(), at: 500 });
    worker.handle_more(Ask::Reminded { chat: PEER.into(), id: "a".into() });
    let reminders = told(&events).into_iter().filter_map(|tell| if let Tell::Reminders(list) = tell { Some(list) } else { None });
    let last = reminders.last().unwrap();
    assert_eq!((last.len(), last[0].at, last[0].told), (1, 500, true));

    let mark = crate::more::Mark { id: "1".into(), name: " Address ".into(), colour: "teal".into() };
    worker.handle_more(Ask::SaveMark(mark));
    worker.handle_more(Ask::MarkMessages { mark: "1".into(), messages: vec![(PEER.into(), "a".into())], on: true });
    worker.handle_more(Ask::LoadMarkedWith { mark: "1".into() });
    let tells = told(&events);
    let tagged = tells.iter().rev().find_map(|tell| if let Tell::Marks { marks, marked } = tell { Some((marks, marked)) } else { None });
    let (marks, marked) = tagged.unwrap();
    assert_eq!((marks[0].name.as_str(), marked.len()), ("Address", 1));
    assert!(tells.iter().any(|tell| matches!(tell, Tell::MarkedWith { list, .. } if list.len() == 1)));
}

#[test]
fn a_chat_can_be_cleared_with_its_starred_messages() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(PEER, "Fixture").unwrap();
    for id in ["a", "b"] {
        worker.archive.insert_message(&message(PEER, id, false, Delivery::None, Content::text(id)), None).unwrap();
    }
    worker.archive.set_star(PEER, "b", true, 100, false).unwrap();
    worker.handle_more(Ask::ClearedWhole { chat: PEER.into(), through: 100 });
    assert!(worker.archive.messages(PEER, None, 10).unwrap().is_empty());
    assert!(worker.archive.chat(PEER).unwrap().is_some());
    assert!(events.try_iter().any(|event| matches!(event, Event::ChatCleared { delete_starred: true, .. })));
}

#[test]
fn posts_of_a_channel_are_kept_with_their_numbers() {
    const CHANNEL: &str = "120363000000000009@newsletter";
    let (mut worker, events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.archive.ensure_chat(CHANNEL, "News").unwrap();
    let post = |id: &str, server| crate::more::Post {
        id: id.into(),
        server,
        at: server as i64,
        mine: false,
        raw: wa::Message::text(id).encode_to_vec(),
        reactions: vec![("👍".into(), 3)],
        views: Some(9),
        votes: Vec::new(),
    };
    worker.channel_posts(CHANNEL.into(), vec![post("new", 20)], false);
    worker.channel_posts(CHANNEL.into(), vec![post("old", 10)], true);
    let page = events.try_iter().filter_map(|event| match event {
        Event::Messages { messages, older: true, .. } => Some(messages),
        _ => None,
    });
    assert_eq!(page.last().unwrap().iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["old"]);
    assert_eq!(worker.archive.oldest_channel_post(CHANNEL).unwrap(), Some(10));

    worker.channel_reacted(CHANNEL, "new", "❤️");
    worker.channel_reacted(CHANNEL, "new", "👍");
    let known = worker.archive.channel_post(CHANNEL, "new").unwrap().unwrap();
    assert_eq!((known.reactions, known.mine.as_str()), (vec![("👍".into(), 4)], "👍"));
}

#[test]
fn viewers_and_reactions_of_our_own_status_are_kept() {
    let (mut worker, events, _inbox, _wa) = worker();
    worker.privacy_ready = true;
    worker.status_posted(1, "s".into(), Content::text("hello"), None);
    let mut info = MessageInfo::default();
    info.source.sender = PEER.parse().unwrap();
    let mut key = wa::MessageKey::default();
    key.id = Some("s".into());
    let mut reaction = wa::message::ReactionMessage::default();
    reaction.key = MessageField::some(key);
    reaction.text = Some("❤️".into());
    let mut base = wa::Message::default();
    base.reaction_message = MessageField::some(reaction);
    worker.status_reaction(&base, &info);
    worker.handle_more(Ask::LoadStatusViewers { id: "s".into() });
    let seen = told(&events).into_iter().find_map(|tell| match tell {
        Tell::StatusViewers { people, .. } => Some(people),
        _ => None,
    });
    let seen = seen.unwrap();
    assert_eq!((seen.len(), seen[0].person.as_str(), seen[0].reaction.as_str()), (1, PEER, "❤️"));
}

#[test]
fn only_a_file_from_the_cache_makes_room_for_another_try() {
    use crate::model::{Media, MediaState, StatusUpdate};
    let (mut worker, _events, _inbox, _wa) = worker();
    let cache = worker.dirs.media_cache_dir();
    std::fs::create_dir_all(&cache).unwrap();
    let mut put = |id: &str, from_me: bool, path: Option<std::path::PathBuf>| {
        if let Some(path) = &path {
            std::fs::write(path, b"no picture").unwrap();
        }
        let media = Media { mime: "image/jpeg".into(), size: 10, width: None, height: None, album: None, path, state: MediaState::Idle };
        let status = StatusUpdate {
            id: id.into(),
            sender: PEER.into(),
            sender_name: None,
            timestamp: crate::util::now(),
            from_me,
            content: Content::Image { caption: None, media, motion: None },
            background: None,
            viewed: false,
            download_failed: false,
        };
        worker.archive.put_status(&status).unwrap();
        worker.handle_more(Ask::StatusAgain { id: id.into() });
        worker.archive.status(id).unwrap().unwrap().download_failed
    };
    let theirs = cache.join("theirs.jpg");
    put("theirs", false, Some(theirs.clone()));
    assert!(!theirs.exists());

    // Our own one may be the only copy there is
    let ours = cache.join("ours.jpg");
    assert!(put("ours", true, Some(ours.clone())));
    assert!(ours.exists());
    assert!(put("nowhere", false, None));
}

/// A worker in a call, with a group's call ringing beside it.
async fn busy_worker() -> (Worker, std::sync::mpsc::Receiver<Event>) {
    use crate::calls::{Call, test_offers::group_offer};
    let (mut worker, events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(GROUP, "Book club").unwrap();
    worker.me_lid = Some("200000000000009@lid".to_owned());
    worker.call = Some(super::super::calls::CallRuntime::new(Call::test_answered(PEER), None));
    worker.call_signaling(&group_offer(Vec::new())).await;
    (worker, events)
}

#[tokio::test]
async fn a_second_call_rings_beside_the_running_one() {
    let _on = crate::calls::override_group_calls(true);
    let (mut worker, events) = busy_worker().await;
    let ringing = told(&events);
    assert!(matches!(&ringing[..], [Tell::SecondCall(Some(call))] if call.chat == GROUP));
    assert_eq!(worker.call.as_ref().unwrap().call.chat(), PEER);

    // Whoever rang gave up
    assert!(worker.call_resolved(crate::calls::test_offers::CALL_ID, None));
    assert!(matches!(&told(&events)[..], [Tell::SecondCall(None)]));
    assert!(worker.call.is_some() && worker.more.second.is_none());
    let filed = worker.archive.call_log(10).unwrap();
    assert!(matches!(filed[0].content, Content::Call { status: crate::calls::CallOutcome::Missed, .. }));
}

#[tokio::test]
async fn the_second_call_stays_when_the_first_one_is_over() {
    let _on = crate::calls::override_group_calls(true);
    let (mut worker, events) = busy_worker().await;
    worker.hangup_call().await;
    let call = &worker.call.as_ref().unwrap().call;
    assert_eq!((call.chat(), call.phase()), (GROUP, crate::calls::CallPhase::Incoming));
    assert!(worker.more.second.is_none());
    let calls: Vec<String> = events
        .try_iter()
        .filter_map(|event| if let Event::Call(update) = event { Some(update.chat) } else { None })
        .collect();
    assert_eq!(calls, [PEER, GROUP]);
}

fn named(worker: &Worker, id: &str) -> Option<String> {
    let kept = worker.archive.contact(id).unwrap().and_then(|contact| contact.push_name);
    assert_eq!(kept, worker.contacts.get(id).and_then(|contact| contact.push_name.clone()), "archive and memory agree");
    kept
}

#[tokio::test]
async fn whoever_only_reacts_or_votes_has_a_name() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.archive.ensure_chat(GROUP, "Fixture").unwrap();
    let key = || {
        let mut key = wa::MessageKey::default();
        key.id = Some("m".into());
        key
    };
    let mut reaction = wa::Message::default();
    reaction.reaction_message = MessageField::some({
        let mut reaction = wa::message::ReactionMessage::default();
        reaction.key = MessageField::some(key());
        reaction.text = Some("🙏".into());
        reaction
    });
    let mut vote = wa::Message::default();
    vote.poll_update_message = MessageField::some({
        let mut vote = wa::message::PollUpdateMessage::default();
        vote.poll_creation_message_key = MessageField::some(key());
        vote
    });
    let people = [("15550002222@s.whatsapp.net", "Ada", reaction), ("15550003333@s.whatsapp.net", "Grace", vote)];
    for (id, name, message) in people {
        let info = MessageInfo {
            source: MessageSource {
                chat: GROUP.parse().unwrap(),
                sender: id.parse().unwrap(),
                is_group: true,
                ..Default::default()
            },
            push_name: name.into(),
            ..Default::default()
        };
        worker.ingest(&Arc::new(message), &info);
        assert_eq!(named(&worker, id).as_deref(), Some(name));
    }
}

#[test]
fn a_name_follows_from_the_privacy_id_to_the_number() {
    let (mut worker, _events, _inbox, _wa) = worker();
    worker.remember_push_name("9@lid", "Ada");
    worker.learn_lid("9", "15550002222");
    assert_eq!(named(&worker, "15550002222@s.whatsapp.net").as_deref(), Some("Ada"));
    // The one that is there already came with the number, so it stays
    worker.remember_push_name("8@lid", "Old");
    worker.remember_push_name("15550003333@s.whatsapp.net", "Grace");
    worker.learn_lid("8", "15550003333");
    assert_eq!(named(&worker, "15550003333@s.whatsapp.net").as_deref(), Some("Grace"));
}

#[test]
fn commands_are_read_as_the_window_writes_them() {
    let ask = |text: &str| serde_json::from_str::<Ask>(text).unwrap();
    assert!(matches!(
        ask(r#"{"do":"pin_for","chat":"a","id":"b","time":"month"}"#),
        Ask::PinFor { time: crate::more::PinTime::Month, .. }
    ));
    let Ask::SendPollWith { poll, .. } =
        ask(r#"{"do":"send_poll_with","chat":"a","question":"?","options":["1","2"],"correct":1}"#)
    else {
        panic!()
    };
    assert_eq!((poll.options.len(), poll.correct, poll.several), (2, Some(1), false));
    let Ask::Hunt(hunt) = ask(r#"{"do":"hunt","kind":"link","text":"x"}"#) else { panic!() };
    assert_eq!((hunt.kind.as_str(), hunt.chat.as_str()), ("link", ""));
    assert!(serde_json::from_str::<Ask>(r#"{"do":"due"}"#).is_err());
}
