//! Made-up answers to the commands of `engine/src/more.rs`.

use engine::backend::Event;
use engine::model::{ChatKind, Label};
use engine::more::{Answer, Ask, FileSet, Notice, Plan, Scheduled, SetFile, StatusView, StoredFile, Tell};
use engine::privacy::{PrivacyChoice, PrivacyKind};
use serde_json::{Value, json};

use super::*;

pub(super) const BOOKS: &str = "120363000000000004@g.us";
const NEWS_LINK: &str = "https://whatsapp.com/channel/0029VaDemoNews";
/// Channels to be found: id, name, description, category, followers
const DIRECTORY: [(&str, &str, &str, &str, u64); 9] = [
    ("120363000000000020@newsletter", "Mountain weather", "The outlook for hikers, every morning", "NEWS", 48_200),
    ("120363000000000050@newsletter", "City museum", "Exhibitions, tours and late openings", "ORGANIZATIONS", 12_840),
    ("120363000000000051@newsletter", "Harbour radio", "Music and news from the coast", "ENTERTAINMENT", 1_310_000),
    ("120363000000000052@newsletter", "Twenty minute meals", "One recipe a day with few ingredients", "LIFESTYLE", 964_000),
    ("120363000000000053@newsletter", "Lakeside Railway", "Timetables and changes on all lines", "BUSINESS", 7_120),
    ("120363000000000054@newsletter", "Northern league", "Results and line-ups of the second division", "SPORTS", 218_000),
    ("120363000000000055@newsletter", "Old maps", "A map a week and what it tells", "PEOPLE", 33_900),
    ("120363000000000056@newsletter", "Garden calendar", "What to sow, plant and harvest now", "LIFESTYLE", 152_000),
    ("120363000000000057@newsletter", "Night sky", "What can be seen without a telescope", "NEWS", 87_500),
];

/// How the ids of channels made in the demo begin
const OWN_CHANNEL: &str = "12036300000000093";
const HOUR: i64 = 3600;

#[derive(Default)]
pub(super) struct Extra {
    details: HashMap<String, Value>,
    kept: HashMap<String, Vec<String>>,
    notices: HashMap<String, Vec<Notice>>,
    /// The other admin of our channel is a follower again
    dismissed: bool,
    /// Channels of others I run too
    runs: Vec<String>,
    /// My username and its key, once they were changed
    username: Option<(String, String)>,
    /// What WhatsApp put together about me, by its kind
    reports: Vec<(String, String)>,
    scheduled: Vec<Scheduled>,
    lists: Vec<Label>,
    asking: Vec<(String, i64)>,
    tags: HashMap<String, serde_json::Map<String, Value>>,
    pub(super) statuses: Vec<StatusUpdate>,
    muted_status: Vec<String>,
    audience: Value,
    timer: u32,
    no_previews: bool,
    /// What was changed since the start
    pub(super) privacy: HashMap<PrivacyKind, PrivacyChoice>,
    except: HashMap<String, Vec<String>>,
    pub(super) communities: Vec<CommunityInfo>,
    /// Files that were deleted and can be downloaded again
    pub(super) gone: HashMap<String, PathBuf>,
    /// Status updates whose file is on its way, and when it will be there
    loading: HashMap<String, Instant>,
}

impl Extra {
    /// The status updates as they are now, without the files that are still on their way
    pub(super) fn statuses_now(&mut self) -> Vec<StatusUpdate> {
        self.loading.retain(|_, there| *there > Instant::now());
        let mut statuses = self.statuses.clone();
        for status in statuses.iter_mut().filter(|status| self.loading.contains_key(&status.id)) {
            if let Content::Image { media, .. } | Content::Video { media, .. } = &mut status.content {
                media.path = None;
            }
        }
        statuses
    }
}

pub(super) fn unsupported(what: &str) -> Content {
    Content::Unsupported { what: what.into() }
}

impl Demo {
    fn tell(&mut self, after: u64, tell: Tell) {
        self.later(after, Event::More(tell));
    }

    fn done(&mut self, text: &str) {
        self.tell(200, Tell::Done(text.into()));
    }

    pub(super) fn write_more(&mut self) {
        let now = util::now();
        self.extra.lists = ["Neighbours", "Work"]
            .iter()
            .enumerate()
            .map(|(at, name)| Label { id: (at + 20).to_string(), name: (*name).into(), color_hex: "#1daa61".into(), created_at: at as i64 })
            .collect();
        self.extra.audience = json!({ "mode": "contacts", "people": [] });
        self.extra.reports = vec![("channels".into(), "ready".into())];
        self.extra.asking = vec![(STRANGER.into(), now - 4000), ("447700900198@s.whatsapp.net".into(), now - 90_000)];
        self.extra.notices.insert(
            CHOIR.into(),
            vec![Notice {
                id: "c1".into(), at: now - 9 * 86_400, kind: "add".into(), who: STRANGER.into(), whom: vec![ME.into()],
                ..Notice::default()
            }],
        );
        self.extra.notices.insert(
            FAMILY.into(),
            vec![Notice {
                id: "f1".into(), at: now - 390 * 60, kind: "history".into(), who: GRACE.into(), whom: vec![SAM.into()],
                ..Notice::default()
            }],
        );
        self.extra.tags.insert(HIKE.into(), [(EMMA.to_owned(), json!("Route planner"))].into_iter().collect());
        self.extra.notices.insert(
            HIKE.into(),
            vec![Notice {
                id: "n1".into(), at: now - 1488 * 60, kind: "add".into(), who: EMMA.into(), whom: vec![LIAM.into(), OLIVIA.into()],
                ..Notice::default()
            }],
        );
        self.add(
            BOOKS,
            "Book club 📚",
            |s| {
                s.say(4 * 1440 + 90, GRACE, "This was passed around in my street, please read it").forwarded = true;
                s.show(4 * 1440 + 80, OLIVIA, unsupported("event"));
                s.show(4 * 1440 + 60, NOAH, Content::Poll {
                    question: "Who wrote “Middlemarch”?".into(),
                    options: vec!["Jane Austen".into(), "George Eliot".into(), "Emily Brontë".into()],
                    state: PollState { selectable: 1, counts: vec![1, 2, 0], voters: 3, can_vote: true, history_complete: true, ..PollState::default() },
                });
                s.show(4 * 1440 + 50, OLIVIA, unsupported("group invite"));
                s.show(4 * 1440 + 45, HARBOUR, unsupported("product"));
                s.show(4 * 1440 + 40, NOAH, unsupported("call"));
                s.say(4 * 1440 + 30, OLIVIA, "Call the shop at +44 7700 900110 or write to books@example.org, they open on 12 January at 10:00");
                s.say(4 * 1440 + 20, ME, "I can bring the old edition").status = Delivery::Failed;
            },
            |chat| {
                chat.participants = [OLIVIA, NOAH, GRACE, HARBOUR, ME].map(str::to_owned).to_vec();
                chat.group_description = Some("One book a month".into());
                chat.admin = true;
                chat.info_locked = Some(true);
                chat.ephemeral_expiration = Some(7_776_000);
                chat.labels = vec!["20".into()];
                chat.group_settings = Some(GroupSettings {
                    announce: false, members_add: false, approval: true, members_share_link: false,
                    admins: vec![OLIVIA.into(), ME.into()], super_admins: vec![OLIVIA.into()], ..GroupSettings::default()
                });
            },
        );
        let id = |n: u32| format!("120363000000000004-{n}");
        let start = now / 86_400 * 86_400 + 5 * 86_400 + 18 * HOUR;
        let details = [
            (id(0), json!({ "often": true })),
            (id(1), json!({ "event": {
                "name": "Reading evening", "text": "We talk about the first five chapters. Tea is there, bring a cushion",
                "start": start, "end": start + 2 * HOUR, "place": "Harbour Café", "link": null, "call": false, "canceled": false,
                "guests": true, "mine": null, "my_guests": 0,
                "answers": [
                    { "id": NOAH, "answer": "going", "guests": 1, "at": now - 4 * 86_400 },
                    { "id": GRACE, "answer": "maybe", "guests": 0, "at": now - 4 * 86_400 },
                ],
            } })),
            (id(2), json!({ "rules": { "quiz": true, "correct": 1, "end": now + 30 * HOUR, "hidden": false } })),
            (id(3), json!({ "invite": {
                "jid": "120363000000000098@g.us", "code": "AbCdEf", "expires": now + 2 * 86_400, "name": "Poetry nights",
                "text": "Follow this link to join my WhatsApp group",
            } })),
            (id(4), json!({ "product": {
                "name": "Reading lamp", "text": "Warm light, clip for thick books", "price": "24.90 GBP",
                "link": "https://example.org/lamp", "seller": HARBOUR,
            } })),
            (id(5), json!({ "planned_call": { "at": start + 24 * HOUR, "video": true, "title": "Call with the author" } })),
            ("447700900106-0".to_owned(), json!({ "invite": {
                "jid": "120363000000000056@newsletter", "channel": true, "expires": now + 5 * 86_400, "name": "Garden calendar",
                "text": "Would you like to help me with the winter posts?",
            } })),
            ("120363000000000020-0".to_owned(), json!({ "views": 18_420, "reactions": [["👍", 312], ["☀️", 95], ["❤️", 41]], "mine": "" })),
            ("120363000000000020-1".to_owned(), json!({ "views": 12_100, "reactions": [], "mine": "", "votes": [210, 780, 455], "vote": [] })),
        ];
        self.extra.details = details.into_iter().collect();
        self.extra.kept.insert(BOOKS.into(), vec![id(6)]);
        let notice = |id: &str, minutes: i64, kind: &str, who: &str, whom: &[&str], text: &str| Notice {
            id: id.into(),
            at: now - (4 * 1440 + minutes) * 60,
            kind: kind.into(),
            who: who.into(),
            whom: whom.iter().map(|id| (*id).to_owned()).collect(),
            text: text.into(),
        };
        self.extra.notices.insert(
            BOOKS.into(),
            vec![
                notice("b1", 100, "create", OLIVIA, &[], "Book club"),
                notice("b2", 99, "add", OLIVIA, &[ME, GRACE], ""),
                notice("b3", 98, "join", NOAH, &[NOAH], ""),
                notice("b4", 55, "subject", ME, &[], "Book club 📚"),
                notice("b5", 48, "promote", OLIVIA, &[ME], ""),
                notice("b6", 47, "locked", OLIVIA, &[], ""),
            ],
        );
    }

    /// What the engine tells about a chat together with its messages.
    pub(super) fn tell_chat(&mut self, chat: &str) {
        let ids: Vec<String> = self.messages.get(chat).into_iter().flatten().map(|message| message.id.clone()).collect();
        let details = ids.iter().filter_map(|id| Some((id.clone(), self.extra.details.get(id)?.clone()))).collect();
        self.tell(0, Tell::Details(details));
        let kept = self.extra.kept.get(chat).cloned().unwrap_or_default();
        self.tell(0, Tell::Kept { chat: chat.into(), ids: kept });
        let items = self.extra.notices.get(chat).cloned().unwrap_or_default();
        self.tell(0, Tell::Notices { chat: chat.into(), items, all: true });
    }

    fn put_details(&mut self, id: String, value: Value) {
        self.extra.details.insert(id.clone(), value.clone());
        self.tell(0, Tell::Details(vec![(id, value)]));
    }

    fn lists_changed(&mut self) {
        let lists = self.extra.lists.clone();
        self.later(30, Event::Labels(lists));
    }

    pub(super) fn statuses_changed(&mut self) {
        let statuses = self.extra.statuses.clone();
        let details: serde_json::Map<String, Value> = statuses
            .iter()
            .map(|status| {
                let views = if status.from_me { json!({ "views": 3, "reactions": 1 }) } else { json!({ "font": 8 }) };
                (status.id.clone(), views)
            })
            .collect();
        self.tell(20, Tell::Event("status_details", json!(details)));
        self.later(30, Event::Statuses(statuses));
        let mine: serde_json::Map<String, Value> = self
            .extra
            .statuses
            .iter()
            .filter(|status| status.from_me)
            .map(|status| (status.id.clone(), json!({ "views": 3, "reactions": 1 })))
            .chain([("s2".to_owned(), json!({ "font": 7 }))])
            .collect();
        self.tell(30, Tell::Event("status_details", Value::Object(mine)));
    }

    /// There is no made-up clip, so it is a video somebody sent or posted before, the largest one.
    pub(super) fn any_clip(&self) -> Option<PathBuf> {
        let sent = self.messages.values().flatten().map(|message| &message.content);
        sent.chain(self.extra.statuses.iter().map(|status| &status.content))
            .filter_map(|content| match content {
                Content::Video { media, .. } => media.path.clone(),
                _ => None,
            })
            .max_by_key(|path| path.metadata().map_or(0, |file| file.len()))
    }

    /// Downloads the file of a status update, which takes a moment. One with "hopeless" in its name stays as it is.
    pub(super) fn load_status(&mut self, id: &str) {
        let (cake, clip) = (self.folder.join("cake.jpg"), self.any_clip());
        let Some(status) = self.extra.statuses.iter_mut().find(|status| status.id == id) else { return };
        let (media, better) = match &mut status.content {
            Content::Image { media, .. } => (media, Some(cake)),
            Content::Video { media, .. } => (media, clip),
            _ => return,
        };
        let hopeless = media.path.take_if(|path| path.to_string_lossy().contains("hopeless"));
        media.path = hopeless.or(better);
        self.extra.loading.insert(id.to_owned(), Instant::now() + Duration::from_millis(900));
        // What they say is put in when their time comes
        self.later(10, Event::Statuses(Vec::new()));
        self.later(900, Event::Statuses(Vec::new()));
    }

    pub(super) fn post_status(&mut self, attempt: u64, content: Content, background: Option<u32>) {
        self.count += 1;
        self.extra.statuses.push(StatusUpdate {
            id: format!("mine-{}", self.count),
            sender: ME.into(),
            sender_name: None,
            timestamp: util::now(),
            from_me: true,
            content,
            background,
            viewed: true,
            download_failed: false,
        });
        self.statuses_changed();
        self.later(400, Event::StatusPosted { attempt });
    }

    fn plan(&mut self, chat: &str, plan: Plan) {
        self.send(chat, unsupported("event"), None);
        let link = (!plan.call.is_empty()).then(|| format!("https://call.whatsapp.com/{}/DemoCall", plan.call));
        let id = format!("sent-{}", self.count);
        self.put_details(id, json!({ "event": {
            "name": plan.name, "text": plan.text, "start": plan.start, "end": plan.end, "place": Some(plan.place).filter(|place| !place.is_empty()),
            "link": link, "call": link.is_some(), "canceled": false, "guests": plan.guests, "mine": "going", "my_guests": 0,
            "answers": [{ "id": ME, "answer": "going", "guests": 0, "at": util::now() }],
        } }));
    }

    fn answer_event(&mut self, id: String, answer: Answer, guests: i32) {
        let Some(mut details) = self.extra.details.get(&id).cloned() else { return };
        let event = &mut details["event"];
        event["mine"] = json!(answer.name());
        event["my_guests"] = json!(guests);
        if let Some(answers) = event["answers"].as_array_mut() {
            answers.retain(|given| given["id"] != ME);
            answers.push(json!({ "id": ME, "answer": answer.name(), "guests": guests, "at": util::now() }));
        }
        self.put_details(id, details);
    }

    fn join(&mut self, id: &str, name: &str) {
        self.add(id, name, |_| {}, |chat| {
            chat.last_activity = util::now();
            chat.participants = [OLIVIA, LIAM, ME].map(str::to_owned).to_vec();
        });
        let chat = self.chats.last().expect("just added").clone();
        self.later(100, Event::ChatUpdated(Box::new(chat)));
        self.tell(140, Tell::Open(id.into()));
    }

    fn channel(&self, id: &str) -> Value {
        let own = id.starts_with(OWN_CHANNEL);
        let name = self.chats.iter().find(|chat| chat.id == id).map_or("Mountain weather", |chat| chat.name.as_str());
        json!({
            "id": id, "name": name, "text": if own { "" } else { "Forecasts for walkers, every morning and evening" }, "followers": if own { 1 } else { 48_210 },
            "verified": !own, "link": NEWS_LINK, "created": 1_700_000_000,
            "role": if own { "owner" } else if self.extra.runs.iter().any(|chat| chat == id) { "admin" } else { "follower" },
        })
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn answer_more(&mut self, ask: Ask) {
        match ask {
            Ask::SendSet(set) => {
                let FileSet { chat, files, documents, view_once, quoting } = *set;
                let mut quoting = quoting.map(|target| target.id);
                for SetFile { path, caption, gif, note, .. } in files {
                    let mime = mime_guess2::from_path(&path).first_or_octet_stream().to_string();
                    let file_name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                    let media = media(path, &mime, (0, 0));
                    let content = if mime.starts_with("image/") && !documents {
                        Content::Image { caption, media, motion: None }
                    } else if mime == "video/mp4" && !documents {
                        Content::Video { caption, media, seconds: Some(5), gif, note }
                    } else {
                        Content::Document { media, file_name, caption, pages: None }
                    };
                    self.send(&chat, if view_once { once(&content) } else { content }, quoting.take());
                }
            }
            Ask::Retry { chat, id } => {
                for (after, status) in [(300, Delivery::Sent), (900, Delivery::Delivered)] {
                    self.change_message(&chat, &id, after, |message| message.status = status);
                }
            }
            Ask::PinFor { chat, id, .. } => self.answer(Command::SetMessagePinned { chat, message: id, pinned: true }),
            Ask::Keep { chat, id, on } => {
                let kept = self.extra.kept.entry(chat.clone()).or_default();
                kept.retain(|known| *known != id);
                if on {
                    kept.push(id);
                }
                let ids = kept.clone();
                self.tell(100, Tell::Kept { chat, ids });
            }
            Ask::RevokeAsAdmin { chat, id } => {
                self.change_message(&chat, &id, 80, |message| message.content = Content::Revoked);
            }
            Ask::EditCaption { chat, id, text } => self.change_message(&chat, &id, 50, |message| {
                if let Some(caption) = crate::timeline::caption_mut(&mut message.content) {
                    *caption = Some(text);
                }
                message.edited = true;
            }),
            Ask::Report { .. } => self.done("Reported to WhatsApp"),
            Ask::ReportToAdmins { .. } => self.done("Reported to the group admins"),
            Ask::Hunt(hunt) => {
                let key = hunt.text.to_lowercase();
                let mut messages: Vec<Message> = self
                    .messages
                    .values()
                    .flatten()
                    .filter(|message| hunt.chat.is_empty() || message.chat == hunt.chat)
                    .filter(|message| match hunt.sender.as_str() {
                        "" => true,
                        "me" => message.from_me,
                        sender => message.sender == sender,
                    })
                    .filter(|message| {
                        hunt.from.is_none_or(|from| message.timestamp >= from)
                            && hunt.until.is_none_or(|until| message.timestamp < until)
                    })
                    .filter(|message| match hunt.kind.as_str() {
                        "media" => matches!(message.content, Content::Image { .. } | Content::Video { gif: false, .. }),
                        "image" => matches!(message.content, Content::Image { .. }),
                        "video" => matches!(message.content, Content::Video { gif: false, .. }),
                        "gif" => matches!(message.content, Content::Video { gif: true, .. }),
                        "link" => matches!(&message.content, Content::Text { text, .. } if text.contains("://")),
                        "audio" => matches!(message.content, Content::Audio { voice_note: false, .. }),
                        "voice" => matches!(message.content, Content::Audio { voice_note: true, .. }),
                        "document" => matches!(message.content, Content::Document { .. }),
                        "poll" => matches!(message.content, Content::Poll { .. }),
                        "location" => matches!(message.content, Content::Location { .. }),
                        "contact" => matches!(message.content, Content::Contact { .. }),
                        _ => true,
                    })
                    .filter(|message| key.is_empty() || message.text_matching(&key).is_some())
                    .cloned()
                    .collect();
                let size = |message: &Message| message.content.media().map_or(0, |media| media.size);
                match hunt.order.as_str() {
                    "old" => messages.sort_by_key(|message| message.timestamp),
                    "big" => messages.sort_by_key(|message| std::cmp::Reverse(size(message))),
                    _ => messages.sort_by_key(|message| std::cmp::Reverse(message.timestamp)),
                }
                let messages = messages.into_iter().skip(hunt.skip).collect();
                self.tell(20, Tell::Found { hunt, messages });
            }

            Ask::LoadFiles => {
                let mut files: Vec<StoredFile> = self
                    .messages
                    .values()
                    .flatten()
                    .filter_map(|message| {
                        let media = message.content.media()?;
                        let (kind, name) = match &message.content {
                            Content::Image { .. } => ("image", ""),
                            Content::Video { .. } => ("video", ""),
                            Content::Audio { .. } => ("audio", ""),
                            Content::Document { file_name, .. } => ("document", file_name.as_str()),
                            _ => ("sticker", ""),
                        };
                        Some(StoredFile {
                            chat: message.chat.clone(),
                            id: message.id.clone(),
                            at: message.timestamp,
                            kind: kind.into(),
                            path: media.path.clone()?,
                            name: name.into(),
                            // The clips of the demo are tiny
                            size: media.size + if kind == "video" { 24_000_000 } else { 0 },
                        })
                    })
                    .collect();
                files.sort_by_key(|file| std::cmp::Reverse(file.at));
                self.tell(60, Tell::Files(files));
            }
            // Only the password is in it
            Ask::Backup { path, password } => {
                let result = std::fs::write(&path, password.text()).map(|()| path).map_err(|error| error.to_string());
                self.tell(700, Tell::BackedUp(result));
            }
            Ask::Restore { path, password } => {
                let right = std::fs::read_to_string(path).is_ok_and(|text| text == password.text());
                self.tell(
                    700,
                    Tell::Restored(if right {
                        Ok(engine::archive::Added { chats: 2, messages: 1240 })
                    } else {
                        Err("The password is wrong, or this file is no backup".into())
                    }),
                );
            }
            Ask::DeleteFiles { files } => {
                for message in self.messages.values_mut().flatten() {
                    if files.iter().any(|(chat, id)| *chat == message.chat && *id == message.id)
                        && let Some(path) = message.content.media_mut().and_then(|media| media.path.take())
                    {
                        self.extra.gone.insert(message.id.clone(), path);
                    }
                }
                self.tell(120, Tell::FilesDeleted(files));
                self.answer_more(Ask::LoadFiles);
            }

            Ask::SendCards { chat, people } => {
                let vcard: String = people
                    .iter()
                    .map(|person| {
                        let digits: String = person.phone.chars().filter(char::is_ascii_digit).collect();
                        format!("BEGIN:VCARD\nVERSION:3.0\nFN:{}\nTEL;waid={digits}:{}\nEND:VCARD\n", person.name, person.phone)
                    })
                    .collect();
                let display_name = match people.as_slice() {
                    [one] => one.name.clone(),
                    several => format!("{} contacts", several.len()),
                };
                self.send(&chat, Content::Contact { display_name, vcard }, None);
            }
            Ask::SendPollWith { chat, poll } => {
                let state = PollState {
                    selectable: if poll.several { 0 } else { 1 },
                    counts: vec![0; poll.options.len()],
                    can_vote: true,
                    history_complete: true,
                    ..PollState::default()
                };
                self.send(&chat, Content::Poll { question: poll.question, options: poll.options, state }, None);
                let id = format!("sent-{}", self.count);
                let rules = json!({ "quiz": poll.correct.is_some(), "correct": poll.correct, "end": poll.until, "hidden": poll.hide_voters });
                self.put_details(id, json!({ "rules": rules }));
            }
            Ask::SendEvent { chat, plan } => self.plan(&chat, plan),
            Ask::AnswerEvent { id, answer, guests, .. } => self.answer_event(id, answer, guests),
            Ask::SendPlace { chat, latitude, longitude, name, address } => {
                let some = |text: String| Some(text).filter(|text| !text.is_empty());
                self.send(&chat, Content::Location { latitude, longitude, name: some(name), address: some(address) }, None);
            }
            Ask::Schedule { chat, text, at } => {
                self.count += 1;
                self.extra.scheduled.push(Scheduled { chat, id: format!("plan-{}", self.count), at, text, reveal: None });
                self.extra.scheduled.sort_by_key(|one| one.at);
                let list = self.extra.scheduled.clone();
                self.tell(100, Tell::Scheduled(list));
            }
            Ask::Unschedule { id, .. } => {
                self.extra.scheduled.retain(|one| one.id != id);
                let list = self.extra.scheduled.clone();
                self.tell(100, Tell::Scheduled(list));
            }

            Ask::LoadJoinRequests { chat } => {
                let people = if chat == BOOKS { self.extra.asking.clone() } else { Vec::new() };
                self.tell(100, Tell::JoinRequests { chat, people });
            }
            Ask::AnswerJoinRequest { chat, people, accept } => {
                self.extra.asking.retain(|(id, _)| !people.contains(id));
                if accept {
                    self.change_chat(&chat, |chat| chat.participants.extend(people));
                }
                self.answer_more(Ask::LoadJoinRequests { chat });
            }
            Ask::MemberTag { chat, text } => {
                let tags = self.extra.tags.entry(chat.clone()).or_default();
                tags.remove(ME);
                if !text.trim().is_empty() {
                    tags.insert(ME.into(), json!(text.trim()));
                }
                self.answer_more(Ask::LoadTags { chat });
                self.done("Your tag was changed");
            }
            Ask::LoadTags { chat } => {
                let tags = self.extra.tags.get(&chat).cloned().unwrap_or_default();
                self.tell(30, Tell::Event("tags", json!({ "chat": chat, "tags": tags })));
            }
            Ask::MemberRight { chat, right, members } => self.change_chat(&chat, |chat| {
                let settings = chat.group_settings.get_or_insert_default();
                match right.as_str() {
                    "link" => settings.members_share_link = members,
                    _ => settings.members_share_history = members,
                }
            }),
            Ask::ChatPrivacy { chat, on } => {
                self.change_chat(&chat, |chat| chat.group_settings.get_or_insert_default().private = on);
                self.done(if on { "Advanced chat privacy is on" } else { "Advanced chat privacy is off" });
            }
            Ask::AcceptInvite { chat, .. } => self.join(&chat, "Poetry nights"),
            Ask::ShareHistory { .. } => self.done("The last messages were sent"),
            Ask::CreateCommunity { name, text, groups } => {
                self.count += 1;
                let id = format!("12036300000000090{}@g.us", self.count);
                let main = CommunitySubgroup {
                    id: format!("12036300000000091{}@g.us", self.count),
                    name: "Announcements".into(),
                    participant_count: Some(1),
                    is_default_sub_group: true,
                    is_general_chat: false,
                    is_hidden_group: false,
                };
                self.add(&main.id, &name, |_| {}, |chat| {
                    chat.last_activity = util::now();
                    chat.participants = vec![ME.into()];
                    chat.parent_group_jid = Some(id.clone());
                    chat.admin = true;
                });
                let chat = self.chats.last().expect("just added").clone();
                self.later(50, Event::ChatUpdated(Box::new(chat)));
                self.extra.communities.push(CommunityInfo {
                    id: id.clone(), name, description: Some(text), participant_count: Some(1), subgroups: vec![main],
                });
                self.answer_more(Ask::LinkGroups { community: id, groups });
                self.done("Community created");
            }
            Ask::LinkGroups { community, groups } => {
                let names: Vec<(String, String)> =
                    groups.iter().filter_map(|id| Some((id.clone(), self.chat_mut(id)?.name.clone()))).collect();
                if let Some(known) = self.extra.communities.iter_mut().find(|known| known.id == community) {
                    known.subgroups.extend(names.into_iter().map(|(id, name)| CommunitySubgroup {
                        id, name, participant_count: Some(5), is_default_sub_group: false, is_general_chat: false, is_hidden_group: false,
                    }));
                }
                self.answer(Command::RefreshCommunities);
            }
            Ask::UnlinkGroup { community, group } => {
                if let Some(known) = self.extra.communities.iter_mut().find(|known| known.id == community) {
                    known.subgroups.retain(|one| one.id != group);
                }
                self.answer(Command::RefreshCommunities);
            }
            Ask::CreateSubgroup { community, name, .. } => {
                self.count += 1;
                let id = format!("12036300000000092{}@g.us", self.count);
                self.join(&id, &name);
                self.answer_more(Ask::LinkGroups { community, groups: vec![id] });
            }
            Ask::DeactivateCommunity { community } => {
                self.extra.communities.retain(|known| known.id != community);
                self.answer(Command::RefreshCommunities);
            }

            Ask::SaveList { id, name, chats } => {
                let id = if id.is_empty() { (self.extra.lists.len() + 30).to_string() } else { id };
                match self.extra.lists.iter_mut().find(|list| list.id == id) {
                    Some(list) => list.name = name,
                    None => self.extra.lists.push(Label { id: id.clone(), name, color_hex: "#1daa61".into(), created_at: util::now() }),
                }
                let all: Vec<String> = self.chats.iter().map(|chat| chat.id.clone()).collect();
                for chat in all {
                    let on = chats.contains(&chat);
                    let known = self.chats.iter().any(|known| known.id == chat && known.labels.contains(&id));
                    if on != known {
                        self.answer_more(Ask::PutInList { id: id.clone(), chat, on });
                    }
                }
                self.lists_changed();
            }
            Ask::DeleteList { id } => {
                self.extra.lists.retain(|list| list.id != id);
                self.lists_changed();
            }
            Ask::OrderLists { ids } => {
                self.extra.lists.sort_by_key(|list| ids.iter().position(|id| *id == list.id));
                self.lists_changed();
            }
            Ask::OrderFavorites { ids } => {
                for (place, id) in ids.iter().enumerate() {
                    self.change_chat(id, |chat| chat.favorite_position = place as u32);
                }
            }
            Ask::Comment { chat, id, text } => self.send(&chat, Content::text(text), Some(id)),
            Ask::PutInList { id, chat, on } => self.change_chat(&chat, |chat| {
                chat.labels.retain(|known| *known != id);
                if on {
                    chat.labels.push(id);
                }
            }),
            Ask::ClearChatKeeping { chat } => {
                let stars = self.stars.clone();
                if let Some(messages) = self.messages.get_mut(&chat) {
                    let gone: Vec<String> = messages
                        .iter()
                        .filter(|message| !stars.contains(&(chat.clone(), message.id.clone())))
                        .map(|message| message.id.clone())
                        .collect();
                    messages.retain(|message| !gone.contains(&message.id));
                    for id in gone {
                        self.later(40, Event::MessageDeleted { chat: chat.clone(), id });
                    }
                }
            }

            Ask::LoadAccount => {
                let facts = json!({ "timer": self.extra.timer, "no_previews": self.extra.no_previews });
                self.tell(50, Tell::Event("account", facts));
            }
            Ask::DefaultTimer { seconds } => {
                self.extra.timer = seconds;
                self.answer_more(Ask::LoadAccount);
            }
            Ask::LinkPreviews { on } => {
                self.extra.no_previews = !on;
                self.answer_more(Ask::LoadAccount);
            }
            Ask::LoadExcept { kind } => {
                let people = match self.extra.except.get(&kind) {
                    Some(people) => people.clone(),
                    None if kind == "last" => vec![HARBOUR.to_owned()],
                    None => Vec::new(),
                };
                self.tell(60, Tell::Event("privacy_except", json!({ "kind": kind, "people": people })));
            }
            Ask::SaveExcept { kind, people } => {
                if let Some(known) = PrivacyKind::ALL.into_iter().find(|known| known.wire_name() == kind) {
                    self.extra.privacy.insert(known, PrivacyChoice::Except);
                }
                self.extra.except.insert(kind.clone(), people);
                self.answer_more(Ask::LoadExcept { kind });
                self.answer(Command::FetchAccountPrivacy);
            }
            Ask::LoadPerson { id } => {
                let abouts = [(EMMA, "Baking 🍋"), (NOAH, "Hey there! I am using WhatsApp."), (HARBOUR, "Open from 9 to 18")];
                let about = abouts.iter().find(|(known, _)| *known == id).map(|(_, about)| *about);
                let business = (id == HARBOUR).then(|| json!({
                    "text": "Coffee, cake and a view of the boats", "email": "hello@example.org", "websites": ["https://example.org"],
                    "address": "12 Quay Street", "categories": ["Café"], "zone": "Europe/London",
                    "hours": [
                        { "day": "mon", "mode": "specific_hours", "open": 540, "close": 1080 },
                        { "day": "wed", "mode": "specific_hours", "open": 540, "close": 1080 },
                        { "day": "fri", "mode": "open_24h" },
                        { "day": "sat", "mode": "specific_hours", "open": 600, "close": 960 },
                    ],
                }));
                let person = json!({ "about": about, "username": (id == EMMA).then_some("emma.bakes"), "business": business.is_some() });
                self.tell(80, Tell::Event("person", json!({ "id": id, "person": person, "business": business })));
            }
            Ask::FindUsername { name, key } => {
                let found = match (name.as_str(), key.as_str()) {
                    ("emma.bakes", _) => json!({ "username": name, "state": "found", "id": EMMA }),
                    ("secret", "") => json!({ "username": name, "state": "key" }),
                    ("secret", _) => json!({ "username": name, "state": "found", "id": STRANGER }),
                    _ => json!({ "username": name, "state": "none" }),
                };
                self.tell(200, Tell::Event("username_found", found));
            }
            Ask::ForgetContact { id } => {
                let push = PEOPLE.iter().find(|(known, _, _)| *known == id).map(|(_, _, push)| (*push).to_owned());
                let contact = Contact { id, full_name: None, first_name: None, push_name: push, saved: false };
                self.later(60, Event::Contacts(vec![contact]));
            }
            Ask::LoadSecurityCode { id } => {
                let code = "052416583117594060223471986033158042671905338264117750294816";
                self.tell(150, Tell::Event("security_code", json!({ "id": id, "code": code })));
            }
            Ask::About { text, emoji, .. } => {
                let about = format!("{emoji} {text}").trim().to_owned();
                self.later(100, Event::Me { id: ME.into(), lid: None, name: Some("Robin Hale".into()), about: Some(about) });
            }
            Ask::TryProxy { address } => {
                // An address that ends with a zero stands for one that does not answer
                let error = engine::proxy::Proxy::parse(&address)
                    .and_then(|_| if address.ends_with('0') { Err("Nothing answers at this address".into()) } else { Ok(()) })
                    .err();
                self.tell(400, Tell::Event("proxy_tried", json!({ "address": address, "error": error })));
            }
            Ask::LoadUsername => {
                let (name, key) = self.extra.username.clone().unwrap_or_else(|| ("robin.hale".into(), String::new()));
                let key = Some(key).filter(|key| !key.is_empty());
                let own = if name.is_empty() { Value::Null } else { json!({ "name": name, "state": "ACTIVE", "key": key }) };
                self.tell(50, Tell::Event("own_username", own));
            }
            // The one about the channels is ready, the other takes three days once it is asked for
            Ask::AccountReport { kind, action } => {
                let now = util::now();
                if action == "request" {
                    self.extra.reports = vec![(kind.clone(), "pending".into())];
                    self.answer_more(Ask::AccountReport { kind: if kind == "account" { "channels" } else { "account" }.into(), action: "status".into() });
                } else if action == "delete" {
                    self.extra.reports.retain(|(known, _)| *known != kind);
                }
                let known = self.extra.reports.iter().find(|(known, _)| *known == kind);
                let report = match known.map(|(_, state)| state.as_str()) {
                    Some("pending") => json!({ "kind": kind, "state": "pending", "at": now + 3 * 86_400 }),
                    Some(_) => json!({ "kind": kind, "state": "ready", "at": now + 20 * 86_400, "size": 48_000 }),
                    None => json!({ "kind": kind, "state": "none" }),
                };
                self.tell(120, Tell::Event("report", report));
            }
            Ask::SaveReport { .. } => {
                self.tell(300, Tell::Event("report_saved", json!({ "path": "/tmp/My channels activity.zip" })));
            }
            Ask::CheckUsername { name } => {
                let free = !["emma.bakes", "secret"].contains(&name.as_str());
                self.tell(200, Tell::Event("username_checked", json!({ "name": name, "free": free })));
            }
            Ask::SetUsername { name } => {
                let key = self.extra.username.take().map(|(_, key)| key).filter(|_| !name.is_empty()).unwrap_or_default();
                self.extra.username = Some((name.clone(), key));
                self.tell(200, Tell::Event("username_saved", json!({ "name": name, "error": null })));
                self.answer_more(Ask::LoadUsername);
            }
            Ask::SetUsernameKey { key } => {
                let name = self.extra.username.take().map_or_else(|| "robin.hale".into(), |(name, _)| name);
                self.extra.username = Some((name, key.clone()));
                self.tell(200, Tell::Event("username_key_saved", json!({ "key": key, "error": null })));
                self.answer_more(Ask::LoadUsername);
            }

            Ask::StatusVideo { attempt, path, caption } => {
                let content = Content::Video {
                    caption: Some(caption).filter(|caption| !caption.is_empty()), media: media(path, "video/mp4", (1280, 720)),
                    seconds: Some(12), gif: false, note: false,
                };
                self.post_status(attempt, content, None);
            }
            Ask::StatusVoice { attempt, background, .. } => {
                let content = Script::voice(&self.folder, 8, 2);
                self.post_status(attempt, content, Some(background));
            }
            Ask::StatusText { attempt, text, background, .. } => {
                self.post_status(attempt, Content::text(text), Some(background));
            }
            Ask::StatusAgain { id } => self.load_status(&id),
            Ask::FindDay { chat, from } => {
                let known = self.messages.get(&chat).map(Vec::as_slice).unwrap_or_default();
                let place = known.iter().position(|message| message.timestamp >= from);
                let found = place.or(known.len().checked_sub(1)).map(|at| (known[at].id.clone(), known[at].timestamp, at == 0));
                self.tell(30, Tell::FoundDay { chat, from, found });
            }
            Ask::Readers { chat, message } => {
                let receipts = self.receipts(chat, message);
                self.tell(30, Tell::Readers(receipts));
            }
            Ask::ReplyStatus { id, text } => {
                if let Some(sender) = self.extra.statuses.iter().find(|status| status.id == id).map(|status| status.sender.clone()) {
                    self.send(&sender, Content::text(text), None);
                    self.done("Reply sent");
                }
            }
            Ask::ReactStatus { id, emoji } => self.tell(80, Tell::Event("status_reacted", json!({ "id": id, "emoji": emoji }))),
            Ask::DeleteStatus { id } => {
                self.extra.statuses.retain(|status| status.id != id);
                self.statuses_changed();
            }
            Ask::MuteStatus { person, on } => {
                self.extra.muted_status.retain(|known| *known != person);
                if on {
                    self.extra.muted_status.push(person);
                }
                let muted = self.extra.muted_status.clone();
                self.tell(50, Tell::MutedStatus(muted));
            }
            Ask::LoadStatusViewers { id } => {
                let at = util::now() - 300;
                let view = |person: &str, reaction: &str| StatusView { person: person.into(), at, reaction: reaction.into() };
                self.tell(80, Tell::StatusViewers { id, people: vec![view(EMMA, "😍"), view(NOAH, ""), view(GRACE, "")] });
            }
            Ask::StatusAudience { mode, people } => {
                self.extra.audience = json!({ "mode": mode, "people": people });
                self.answer_more(Ask::LoadStatusAudience);
            }
            Ask::LoadStatusAudience => {
                let audience = self.extra.audience.clone();
                self.tell(30, Tell::Event("status_audience", audience));
            }

            Ask::FindChannel { .. } => {
                let mut channel = self.channel(NEWS);
                (channel["id"], channel["name"], channel["role"]) = (json!("120363000000000021@newsletter"), json!("City museum"), json!(""));
                self.tell(200, Tell::Event("channel_found", channel));
            }
            Ask::BrowseChannels { text, view, category, after } => {
                let words = text.to_lowercase();
                let channels: Vec<_> = DIRECTORY
                    .iter()
                    .filter(|(_, name, about, kind, _)| {
                        (category.is_empty() || category == *kind) && (words.is_empty() || format!("{name} {about}").to_lowercase().contains(&words))
                    })
                    .map(|(id, name, about, _, followers)| {
                        json!({ "id": id, "name": name, "text": about, "followers": followers, "verified": *followers > 900_000,
                                "link": "https://whatsapp.com/channel/0029VaDemo" })
                    })
                    .collect();
                let found = json!({ "text": text, "view": view, "category": category, "after": after, "channels": channels, "failed": words == "offline" });
                self.tell(150, Tell::Event("channels_found", found));
            }
            Ask::FollowChannel { id } => {
                let now = util::now();
                let name = DIRECTORY.iter().find(|channel| channel.0 == id).map_or("City museum", |channel| channel.1);
                self.add(&id, name, |s| {
                    s.say(600, &id, "The new exhibition opens on Friday. Entry is free for the first week");
                }, |chat| {
                    chat.kind = ChatKind::Broadcast;
                    chat.last_activity = now;
                });
                let chat = self.chats.last().expect("just added").clone();
                self.later(50, Event::ChatUpdated(Box::new(chat)));
                self.tell(90, Tell::Open(id));
            }
            Ask::ChannelReact { id, emoji, .. } => {
                let mut details = self.extra.details.get(&id).cloned().unwrap_or_else(|| json!({ "views": 10, "reactions": [], "mine": "" }));
                let mut counts: Vec<(String, u64)> = serde_json::from_value(details["reactions"].clone()).unwrap_or_default();
                let before = details["mine"].as_str().unwrap_or_default().to_owned();
                for (known, count) in &mut counts {
                    *count = *count + u64::from(*known == emoji) - u64::from(*known == before);
                }
                if !emoji.is_empty() && !counts.iter().any(|(known, _)| *known == emoji) {
                    counts.push((emoji.clone(), 1));
                }
                counts.retain(|(_, count)| *count > 0);
                (details["mine"], details["reactions"]) = (json!(emoji), json!(counts));
                self.put_details(id, details);
            }
            Ask::ChannelVote { chat, id, options } => {
                let Some(mut details) = self.extra.details.get(&id).cloned() else { return };
                let answers = match self.message_mut(&chat, &id).map(|message| message.content.clone()) {
                    Some(Content::Poll { options, .. }) => options,
                    _ => return,
                };
                for (index, answer) in answers.iter().enumerate() {
                    let before = details["vote"].as_array().is_some_and(|vote| vote.contains(&json!(answer)));
                    let count = details["votes"][index].as_u64().unwrap_or_default();
                    details["votes"][index] = json!(count + u64::from(options.contains(answer)) - u64::from(before));
                }
                details["vote"] = json!(options);
                self.put_details(id, details);
            }
            Ask::EditPost { chat, id, text } => self.change_message(&chat, &id, 80, |message| {
                message.content = Content::text(text);
                message.edited = true;
            }),
            Ask::DeletePost { chat, id } => self.change_message(&chat, &id, 80, |message| message.content = Content::Revoked),
            Ask::ChannelPicture { chat, path } => {
                self.later(100, Event::Avatar { id: chat, full: false, path, changed: true });
                self.done("The picture was changed");
            }
            Ask::LoadChannelPosts { chat, older } => {
                self.later(200, Event::Messages { chat, messages: Vec::new(), older, complete: older });
            }
            Ask::LoadChannel { chat } => {
                let channel = self.channel(&chat);
                self.tell(60, Tell::Event("channel", channel));
            }
            Ask::LoadFollowers { chat } => {
                let now = util::now();
                let role = if self.extra.dismissed { "follower" } else { "admin" };
                let people = json!([
                    { "id": ME, "role": "owner", "since": now - 40 * 86_400 },
                    { "id": OLIVIA, "role": role, "since": now - 30 * 86_400 },
                    { "id": GRACE, "role": "follower", "since": now - 86_400 },
                ]);
                self.tell(80, Tell::Event("followers", json!({ "id": chat, "people": people })));
            }
            Ask::LoadInsights { chat } => {
                let today = util::now() / 86_400 * 86_400;
                let days: Vec<_> = (0..30_i64).map(|day| (today - (29 - day) * 86_400, 3 + day * 7 % 11 + day / 4, day * 5 % 4)).collect();
                let net: i64 = days.iter().map(|day| day.1 - day.2).sum();
                let insights = json!({ "reached": 1_840, "net": net, "days": days, "countries": [["GB", 1_120], ["IE", 310], ["DE", 96], ["PT", 41]] });
                self.tell(90, Tell::Event("insights", json!({ "id": chat, "insights": insights })));
            }
            Ask::InviteChannelAdmins { chat, name, people, text } => {
                for person in people {
                    self.send(&person, unsupported("channel invite"), None);
                    self.put_details(format!("sent-{}", self.count), json!({ "invite": {
                        "jid": chat, "channel": true, "expires": util::now() + 7 * 86_400, "name": name, "text": text,
                    } }));
                }
            }
            Ask::AcceptChannelAdmin { chat } => {
                self.extra.runs.push(chat.clone());
                self.answer_more(Ask::FollowChannel { id: chat.clone() });
                self.answer_more(Ask::LoadChannel { chat });
            }
            Ask::DismissChannelAdmin { chat, .. } => {
                self.extra.dismissed = true;
                self.answer_more(Ask::LoadFollowers { chat });
            }
            Ask::CreateChannel { name, .. } => {
                self.count += 1;
                let id = format!("{OWN_CHANNEL}{}@newsletter", self.count);
                self.add(&id, &name, |_| {}, |chat| chat.last_activity = util::now());
                let chat = self.chats.last().expect("just added").clone();
                self.later(50, Event::ChatUpdated(Box::new(chat)));
                self.tell(90, Tell::Open(id));
            }
            Ask::EditChannel { chat, name, .. } => {
                self.change_chat(&chat, |known| known.name = name);
                self.answer_more(Ask::LoadChannel { chat });
            }
            Ask::DeleteChannel { chat } => self.later(60, Event::ChatRemoved { chat }),
            Ask::PostToChannel { chat, text } => self.send(&chat, Content::text(text), None),

            Ask::CreateCallLink { video } => {
                let link = if video { "https://call.whatsapp.com/video/DemoVideoLink" } else { "https://call.whatsapp.com/voice/DemoVoiceLink" };
                self.tell(200, Tell::Event("call_link", json!({ "link": link, "video": video })));
            }
            Ask::RaiseHand { on } => self.tell(30, Tell::Event("call_hand", json!({ "person": "me", "on": on }))),
            Ask::CallReaction { emoji } => {
                self.tell(30, Tell::Event("call_reaction", json!({ "person": "me", "emoji": emoji })));
                self.tell(900, Tell::Event("call_reaction", json!({ "person": NOAH, "emoji": "👏" })));
            }
            Ask::AddToCall { people } => self.change_call(|call| {
                let group = call.group.get_or_insert_default();
                group.participants.extend(people.into_iter().map(|id| Participant { id, joined: false, video: false }));
            }),
            Ask::AdmitToCall { person, on } => {
                self.tell(50, Tell::Event("call_waiting", json!({ "on": true, "admin": true, "people": [] })));
                if on {
                    self.change_call(|call| {
                        let group = call.group.get_or_insert_default();
                        group.participants.push(Participant { id: person, joined: true, video: false });
                    });
                }
            }
            Ask::CallApproval { on } => {
                let people = if on { vec![STRANGER] } else { Vec::new() };
                self.tell(50, Tell::Event("call_waiting", json!({ "on": on, "admin": true, "people": people })));
            }
            Ask::AnswerSecond { on } => self.answer_second(on),
            Ask::ShareScreen { on } => {
                self.change_call(|call| call.camera_on = on);
                self.call_pictures(40);
                self.tell(300, Tell::Event("call_screen", json!({ "person": "me", "on": on })));
            }
            _ => {}
        }
    }

    pub(super) fn begin_more(&mut self) -> Vec<Event> {
        self.extra.statuses = self.first_statuses();
        self.extra.communities = Self::first_communities();
        vec![Event::Labels(self.extra.lists.clone()), Event::PinLimit(3)]
    }
}
