//! Made-up chats for development, tests and pictures of the app. Nothing here connects to WhatsApp: the demo answers
//! the commands the engine would get, a little later, the way a phone and a friend would.

mod keep;
mod more;
mod people;
mod second;
mod stickers;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use engine::archive::{Pinned, Pinner, Starred};
use engine::backend::{Command, Event, LinkStatus};
use engine::calls::{CallPhase, CallUpdate, GroupCall, Participant};
use engine::model::{
    CallDirection, CallStatus, Chat, ChatActivity, ChatMedia, CommunityInfo, CommunitySubgroup, Contact, Content,
    Delivery, GroupSettings, LastMessage, LinkPreview, Media, MediaItem, MediaState, Message, MessageReceipts,
    PollState, PollVoter, Quoted, Reaction, Recipient, StatusUpdate,
};
use engine::more::Spoken;
use engine::util;

const ME: &str = "491700000001@s.whatsapp.net";
const EMMA: &str = "447700900101@s.whatsapp.net";
const NOAH: &str = "447700900102@s.whatsapp.net";
const MIA: &str = "447700900103@s.whatsapp.net";
const LIAM: &str = "447700900104@s.whatsapp.net";
const OLIVIA: &str = "447700900105@s.whatsapp.net";
const SAM: &str = "447700900106@s.whatsapp.net";
const GRACE: &str = "447700900107@s.whatsapp.net";
const HARBOUR: &str = "447700900110@s.whatsapp.net";
const STRANGER: &str = "447700900199@s.whatsapp.net";
const HIKE: &str = "120363000000000001@g.us";
const FAMILY: &str = "120363000000000002@g.us";
const CHOIR: &str = "120363000000000003@g.us";
const VILLAGE: &str = "120363000000000010@g.us";
/// Of a community somebody else runs, so we can only comment there
const ANNOUNCEMENTS: &str = "120363000000000013@g.us";
const NEWS: &str = "120363000000000020@newsletter";

const PEOPLE: [(&str, &str, &str); 8] = [
    (EMMA, "Emma Clarke", "Emma"),
    (NOAH, "Noah Bennett", "Noah"),
    (MIA, "Mia Fischer", "mia"),
    (LIAM, "Liam O'Brien", "Liam"),
    (OLIVIA, "Olivia Rossi", "Olivia R."),
    (SAM, "Sam Whitaker", "Sam"),
    (GRACE, "Grandma", "Grace"),
    (HARBOUR, "Harbour Café", "Harbour Café"),
];

/// Which account the demo plays.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Usual,
    /// Shows its code for ever
    Unlinked,
    /// Shows a code and is linked once a phone number was entered
    Added,
}

pub(crate) struct Demo {
    folder: PathBuf,
    chats: Vec<Chat>,
    messages: HashMap<String, Vec<Message>>,
    stars: HashSet<(String, String)>,
    pins: Vec<Pinned>,
    waiting: Vec<(Instant, Event)>,
    count: u32,
    /// Of the next message that is sent
    mentions: Vec<engine::model::MentionRef>,
    running: Option<CallUpdate>,
    second: Option<CallUpdate>,
    /// The next file or recording does not get through
    pub lose: bool,
    kind: Kind,
    extra: more::Extra,
    keep: keep::Keep,
    shelf: stickers::Shelf,
    people: people::People,
}

pub(crate) fn text(id: &str, chat: &str, sender: &str, at: i64, text: &str) -> Message {
    let from_me = sender == ME;
    Message {
        id: id.into(),
        chat: chat.into(),
        sender: sender.into(),
        sender_name: None,
        from_me,
        timestamp: at,
        history_order: None,
        content: Content::text(text),
        status: if from_me { Delivery::Read } else { Delivery::None },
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

fn media(path: PathBuf, mime: &str, size: (u32, u32)) -> Media {
    Media {
        mime: mime.into(),
        size: path.metadata().map_or(184_000, |metadata| metadata.len()),
        width: Some(size.0).filter(|width| *width > 0),
        height: Some(size.1).filter(|height| *height > 0),
        album: None,
        path: path.exists().then_some(path),
        state: MediaState::Idle,
    }
}

/// What is left of a message that can be opened once.
fn once(content: &Content) -> Content {
    Content::PhoneOnly { view_once: true, live_location: false, once: engine::model::OnceMedia::of(content) }
}

fn reaction(sender: &str, emoji: &str) -> Reaction {
    Reaction { sender: sender.into(), from_me: sender == ME, emoji: emoji.into() }
}

fn quote(message: &Message) -> Quoted {
    Quoted {
        chat: None,
        id: message.id.clone(),
        sender: message.sender.clone(),
        sender_name: None,
        summary: message.summary(),
        labelled: Some(message.content.labelled()),
        mentions: Vec::new(),
    }
}

/// Builds one chat, minute by minute.
struct Script<'a> {
    folder: &'a Path,
    chat: &'a str,
    now: i64,
    messages: Vec<Message>,
}

impl Script<'_> {
    fn say(&mut self, minutes_ago: i64, sender: &str, words: &str) -> &mut Message {
        let id = format!("{}-{}", self.chat.split('@').next().unwrap_or_default(), self.messages.len());
        self.messages.push(text(&id, self.chat, sender, self.now - minutes_ago * 60, words));
        self.messages.last_mut().expect("just added")
    }

    fn show(&mut self, minutes_ago: i64, sender: &str, content: Content) -> &mut Message {
        let message = self.say(minutes_ago, sender, "");
        message.content = content;
        message
    }

    fn picture(&self, name: &str, size: (u32, u32), caption: Option<&str>) -> Content {
        Content::Image {
            caption: caption.map(str::to_owned),
            media: media(self.folder.join(name), "image/jpeg", size),
            motion: None,
        }
    }

    fn voice(folder: &Path, seconds: u32, seed: u32) -> Content {
        let waveform = (0..64_u32).map(|n| (18 + (n * 37 + seed * 13) % 60 * (n % 7 + 2) / 8) as u8).collect();
        let path = folder.join(format!("voice-{seconds}.ogg"));
        if folder.exists() && !path.exists() {
            // Something that hums, quiet and with pauses like a sentence
            let samples: Vec<f32> = (0..seconds * engine::voice::RATE)
                .map(|n| {
                    let t = n as f32 / engine::voice::RATE as f32;
                    let pitch = 180.0 + 30.0 * (t * 1.7).sin();
                    0.12 * (t * pitch * std::f32::consts::TAU).sin() * (t * 5.0).sin().max(0.0) * (t * 0.8).cos().abs()
                })
                .collect();
            if let Ok(bytes) = engine::voice::encode(&samples) {
                let _ = std::fs::write(&path, bytes);
            }
        }
        Content::Audio {
            media: media(path, "audio/ogg; codecs=opus", (0, 0)),
            seconds: Some(seconds),
            voice_note: true,
            waveform,
        }
    }
}

impl Demo {
    pub fn new(folder: &Path, kind: Kind) -> Self {
        let mut demo = Self {
            folder: folder.join("pictures"),
            chats: Vec::new(),
            messages: HashMap::new(),
            stars: HashSet::new(),
            pins: Vec::new(),
            waiting: Vec::new(),
            count: 0,
            mentions: Vec::new(),
            running: None,
            second: None,
            lose: false,
            kind,
            extra: more::Extra::default(),
            keep: keep::Keep::default(),
            shelf: stickers::Shelf::default(),
            people: people::People::default(),
        };
        if kind != Kind::Added {
            demo.write_chats();
            demo.write_more();
            demo.write_stickers();
        }
        demo
    }

    fn add(&mut self, id: &str, name: &str, script: impl FnOnce(&mut Script), change: impl FnOnce(&mut Chat)) {
        let folder = self.folder.clone();
        let mut writer = Script { folder: &folder, chat: id, now: util::now(), messages: Vec::new() };
        script(&mut writer);
        let messages = writer.messages;
        let mut chat = Chat::new(id.into(), name.into());
        chat.last_activity = messages.last().map_or(0, |last| last.timestamp);
        chat.last = messages.last().map(last_of);
        change(&mut chat);
        self.chats.push(chat);
        self.messages.insert(id.into(), messages);
    }

    fn write_chats(&mut self) {
        self.add(
            HIKE,
            "Weekend hike 🥾",
            |s| {
                s.show(3 * 1440, EMMA, Content::DisappearingTimer { seconds: 0 });
                s.say(1500, EMMA, "Morning everyone! Who is in for *Saturday*?");
                s.say(1498, NOAH, "Me!");
                s.say(1497, NOAH, "But I need to be back by six, my sister is visiting");
                s.say(1490, ME, "I'm in too. Train at 8:12 from platform 4?");
                let last = quote(s.messages.last().expect("written"));
                s.say(1484, MIA, "Works for me, I'll bring the map and _way_ too many snacks").quoted = Some(last);
                s.messages.last_mut().expect("written").reactions =
                    vec![reaction(EMMA, "😂"), reaction(NOAH, "😂"), reaction(ME, "❤️")];
                let content = Content::Poll {
                    question: "Which route?".into(),
                    options: vec!["Ridge path (14 km)".into(), "Lake loop (9 km)".into(), "Depends on the weather".into()],
                    state: PollState {
                        selectable: 1,
                        counts: vec![2, 3, 1],
                        selected: vec![1],
                        voters: 6,
                        can_vote: true,
                        history_complete: true,
                        votes: [(EMMA, 0), (LIAM, 0), (NOAH, 1), (MIA, 1), (ME, 1), (OLIVIA, 2)]
                            .into_iter()
                            .map(|(id, choice)| PollVoter {
                                id: id.into(),
                                name: String::new(),
                                from_me: id == ME,
                                timestamp: s.now - 1300 * 60,
                                choices: vec![choice],
                            })
                            .collect(),
                        ..PollState::default()
                    },
                };
                s.show(1400, EMMA, content);
                let mut picture = s.picture("lake.jpg", (1600, 1067), Some("Found this from last year. *That* spot for lunch again?"));
                if let Content::Image { motion, .. } = &mut picture {
                    *motion = Some(engine::model::Motion::default());
                }
                s.show(95, LIAM, picture).reactions = vec![reaction(MIA, "😍"), reaction(EMMA, "😍"), reaction(NOAH, "👍")];
                s.show(90, LIAM, Script::voice(s.folder, 23, 5));
                s.say(62, ME, "Perfect. I booked the return tickets, here is the plan:\n\n- 8:12 train\n- 9:40 start at the station\n- 13:00 lunch at the lake\n- 17:20 train home");
                s.show(
                    61,
                    ME,
                    Content::Document {
                        media: Media { size: 248_310, ..media(s.folder.join("tickets.pdf"), "application/pdf", (0, 0)) },
                        file_name: "Tickets Saturday.pdf".into(),
                        caption: None,
                        pages: Some(2),
                    },
                )
                .thumbnail = engine::first_page::read(&s.folder.join("tickets.pdf")).map(|first| first.picture);
                let mention = s.say(14, EMMA, "@491700000001 you're the best 🙌");
                mention.mentions = vec![engine::model::MentionRef { user: "491700000001".into(), id: ME.into() }];
                s.say(9, NOAH, "Weather looks great by the way: https://example.org/forecast");
                s.messages.last_mut().expect("written").content = Content::Text {
                    text: "Weather looks great by the way: https://example.org/forecast".into(),
                    preview: Some(LinkPreview {
                        url: "https://example.org/forecast".into(),
                        title: Some("Mountain forecast for Saturday".into()),
                        description: Some("Sunny, 17 °C, light wind from the west. No rain expected until Sunday evening.".into()),
                    }),
                };
                s.say(3, MIA, "Then it's settled ☀️");
            },
            |chat| {
                chat.participants = [EMMA, NOAH, MIA, LIAM, OLIVIA, ME].map(str::to_owned).to_vec();
                chat.group_description = Some("Walks, views and sandwiches. Next one: Saturday".into());
                chat.unread = 2;
                chat.unread_mention = Some("x".into());
                chat.pinned = true;
                chat.pinned_at = 5;
                chat.admin = true;
                chat.info_locked = Some(false);
                chat.group_settings = Some(GroupSettings {
                    announce: false,
                    members_add: true,
                    approval: false,
                    members_share_link: true,
                    admins: vec![EMMA.into(), ME.into()],
                    super_admins: vec![EMMA.into()],
                    ..GroupSettings::default()
                });
            },
        );
        self.add(
            EMMA,
            "Emma Clarke",
            |s| {
                s.say(2 * 1440 + 30, EMMA, "Did you find the recipe?");
                s.say(2 * 1440 + 25, ME, "Yes! https://example.org/lemon-cake");
                s.say(2 * 1440 + 24, ME, "🍋🍰");
                s.show(1440 + 200, ME, Content::Call {
                    video: true, status: CallStatus::Answered, duration: 1264, group: false, participants: None,
                });
                s.say(1440 + 90, EMMA, "That was so good to see you. We should do this every week and not wait until somebody has a birthday");
                s.say(1440 + 88, ME, "Deal 🤝");
                for name in ["cake.jpg", "lake.jpg", "street.jpg", "dinner.jpg", "cat.jpg"] {
                    let picture = s.picture(name, (1200, 900), None);
                    s.show(181, EMMA, picture);
                }
                s.say(180, EMMA, "Some pictures from the weekend");
                s.show(120, ME, Script::voice(s.folder, 8, 2)).status = Delivery::Played;
                s.show(44, EMMA, Script::voice(s.folder, 41, 9));
                s.show(40, EMMA, Content::Revoked);
                let last = quote(&s.messages[s.messages.len() - 3]);
                s.say(38, ME, "Ha, I know exactly what you mean").quoted = Some(last);
                s.say(36, ME, "Can you send me the address again? I'll come straight from work").edited = true;
                s.show(31, EMMA, Content::Location {
                    latitude: 51.4778, longitude: -0.0015, name: Some("Harbour Café".into()), address: Some("12 Quay Street".into()),
                });
                s.say(30, EMMA, "See you at 7 😊").reactions = vec![reaction(ME, "👍")];
            },
            |chat| {
                chat.pinned = true;
                chat.pinned_at = 4;
                chat.favorite = true;
            },
        );
        self.add(
            FAMILY,
            "Family",
            |s| {
                s.say(400, GRACE, "Dear all, dinner is at one o'clock on Sunday. Please tell me who comes. Love, Grandma");
                s.say(380, SAM, "All four of us!");
                s.show(300, ME, Content::Contact {
                    display_name: "Harbour Café".into(),
                    vcard: "BEGIN:VCARD\nVERSION:3.0\nFN:Harbour Café\nTEL;waid=447700900110:+44 7700 900110\nEND:VCARD".into(),
                });
                let picture = s.picture("cat.jpg", (900, 1200), None);
                s.show(75, SAM, picture);
            },
            |chat| {
                chat.participants = [GRACE, SAM, ME].map(str::to_owned).to_vec();
                chat.unread = 1;
                chat.favorite = true;
                chat.info_locked = Some(false);
            },
        );
        self.add(
            NOAH,
            "Noah Bennett",
            |s| {
                s.show(800, NOAH, Content::Call {
                    video: false, status: CallStatus::Missed, duration: 0, group: false, participants: None,
                });
                s.say(140, ME, "Sorry, was in a meeting. What's up?");
                s.say(135, NOAH, "Nothing urgent, just wanted to hear what you think about\n```cargo build --release```\ntaking *four minutes*");
                s.say(110, ME, "That is what coffee is for").status = Delivery::Delivered;
            },
            |_| {},
        );
        self.add(
            CHOIR,
            "City choir",
            |s| {
                let sticker = media(s.folder.join("cat.jpg"), "image/webp", (512, 512));
                s.show(660, OLIVIA, Content::Sticker {
                    media: sticker, animated: false, audio: Some(engine::model::Motion::default()),
                });
                s.show(640, OLIVIA, Content::StickerPack {
                    name: "Bookworms".into(), publisher: "Olivia Rossi".into(), count: 5, caption: None,
                });
                s.say(620, OLIVIA, "The hall is free from 18:30, so we can start with warming up a bit earlier");
                s.show(600, OLIVIA, Content::Revoked);
                s.show(540, LIAM, Content::Audio {
                    media: Media { size: 3_400_000, ..media(PathBuf::from("tenor.mp3"), "audio/mpeg", (0, 0)) },
                    seconds: Some(214), voice_note: false, waveform: Vec::new(),
                });
                s.say(500, LIAM, "Tenor part, bars 12 to 48");
            },
            |chat| {
                chat.participants = [OLIVIA, LIAM, STRANGER, ME].map(str::to_owned).to_vec();
                chat.muted_until = Some(0);
                chat.unread = 12;
                chat.ephemeral_expiration = Some(604_800);
                chat.parent_group_jid = Some(VILLAGE.into());
            },
        );
        self.add(
            ANNOUNCEMENTS,
            "Hillside school",
            |s| {
                s.say(4 * 1440 + 300, OLIVIA, "The gate at the back stays closed until Friday, please use the main entrance");
                let last = quote(&s.messages[s.messages.len() - 1]);
                s.say(4 * 1440 + 220, NOAH, "Can bikes still go to the shed?").quoted = Some(last);
            },
            |chat| {
                chat.participants = [OLIVIA, NOAH, LIAM, ME].map(str::to_owned).to_vec();
                chat.read_only = true;
                chat.is_default_sub_group = true;
                chat.group_settings = Some(GroupSettings { announce: true, super_admins: vec![OLIVIA.into()], ..GroupSettings::default() });
            },
        );
        self.add(
            HARBOUR,
            "Harbour Café",
            |s| {
                s.say(1440 + 700, ME, "Hello! Do you have a table for four tonight at 7?");
                s.say(1440 + 690, HARBOUR, "Hello! Yes, we do. Which name may I write down?");
                s.say(1440 + 688, ME, "Clarke, thank you!");
            },
            |_| {},
        );
        self.add(
            MIA,
            "Mia Fischer",
            |s| {
                s.say(3 * 1440, MIA, "👍");
                s.say(3 * 1440 - 1, MIA, "Bis morgen!");
                s.show(3 * 1440 - 2, MIA, Script::voice(s.folder, 17, 4));
            },
            |chat| chat.marked_unread = true,
        );
        self.add(STRANGER, "", |s| {
            s.say(4 * 1440, STRANGER, "Hi, is the bike still available?").sender_name = Some("Alex".into());
            // The first "a" is Cyrillic
            let text = "I already paid for it, please confirm: https://p\u{430}ypal.com/claim";
            s.say(4 * 1440 - 1, STRANGER, text).sender_name = Some("Alex".into());
        }, |_| {});
        self.add(ME, "", |s| {
            s.say(5 * 1440, ME, "Shopping: oats, apples, coffee, light bulbs");
        }, |_| {});
        for (index, (id, _, _)) in PEOPLE.iter().enumerate().skip(3).take(4) {
            self.add(id, "", |s| {
                if *id == SAM {
                    s.show(10 * 1440, SAM, more::unsupported("channel invite"));
                }
                s.say((6 + index as i64) * 1440, id, "Thanks, talk to you soon");
            }, |chat| chat.archived = *id == SAM);
        }
        // Enough people for a poll with many votes
        let names = ["Ada", "Ben", "Chloe", "Dan", "Ella", "Finn", "Gwen", "Hugo", "Iris", "Jack", "Kate", "Leo", "Maya", "Ned", "Orla", "Paul", "Ruth"];
        let neighbours: Vec<(String, &str)> = [(GRACE.to_owned(), ""), (ME.to_owned(), ""), (NOAH.to_owned(), "")]
            .into_iter()
            .chain(names.iter().enumerate().map(|(at, name)| (format!("4477009002{at:02}@s.whatsapp.net"), *name)))
            .collect();
        self.add("120363000000000011@g.us", "Riverside neighbours", |s| {
            let options = [
                "Tuesday 12 January, 16:00 to 18:00 (right after the market)", "Wednesday 13 January, 16:00 to 18:00",
                "Tuesday 19 January, 14:00 to 16:00", "Monday 25 January, 16:00 to 18:00 (with tea at the mill)",
            ];
            let votes: Vec<PollVoter> = neighbours
                .iter()
                .enumerate()
                .map(|(at, (id, name))| PollVoter {
                    id: id.clone(),
                    name: (*name).into(),
                    from_me: id == ME,
                    timestamp: s.now - (13_040 - at as i64 * 7) * 60,
                    choices: (0..options.len()).filter(|option| [at != 1 && at % 9 != 8, at % 2 == 1, at % 5 == 1, at % 4 != 3][*option]).collect(),
                })
                .collect();
            let count = |option: usize| votes.iter().filter(|vote| vote.choices.contains(&option)).count();
            s.show(9 * 1440 + 90, NOAH, Content::Poll {
                question: "When can you help to paint the boathouse?".into(),
                options: options.map(str::to_owned).to_vec(),
                state: PollState {
                    selectable: 0,
                    counts: (0..options.len()).map(count).collect(),
                    selected: votes[1].choices.clone(),
                    voters: votes.len(),
                    can_vote: true,
                    history_complete: true,
                    votes: votes.clone(),
                    ..PollState::default()
                },
            });
            s.say(9 * 1440, GRACE, "The bridge is closed on Sunday morning because of the run");
        }, |chat| {
            chat.parent_group_jid = Some(VILLAGE.into());
            chat.participants = neighbours.iter().map(|(id, _)| id.clone()).chain([LIAM, MIA, SAM].map(str::to_owned)).collect();
            chat.admin = true;
        });
        self.add(NEWS, "Mountain weather", |s| {
            s.say(200, NEWS, "*Weekend outlook*\n\nHigh pressure brings two sunny days. Take enough water with you");
            s.show(150, NEWS, Content::Poll {
                question: "When do you start walking?".into(),
                options: vec!["Before seven".into(), "After breakfast".into(), "Whenever the coffee is done".into()],
                state: PollState { selectable: 1, history_complete: true, ..PollState::default() },
            });
        }, |chat| {
            chat.unread = 1;
            chat.read_only = false;
        });
        self.stars.insert((EMMA.into(), "447700900101-1".into()));
        self.pins.push(Pinned {
            chat: HIKE.into(),
            id: "120363000000000001-10".into(),
            pinned_at: util::now(),
            expires_at: util::now() + 604_800,
            text: "Perfect. I booked the return tickets, here is the plan".into(),
            from_me: true,
            sent_at: util::now(),
            pinner: Pinner::here(),
        });
    }

    pub fn beginning(&mut self) -> Vec<Event> {
        if self.kind != Kind::Usual {
            let qr = "2@Kd83hfLsnQ0vX7rTq1WmPz5bYcEo9uGaJk4iRtBvN6xMwDh2FyS8lCpUe3ZjAgTn,made/up+key==,for+the+demo==,only==";
            return vec![Event::Link(LinkStatus::Unlinked { qr: Some(qr.into()), pair_code: None, pairing_phone: None })];
        }
        let contact = |(id, name, push): &(&str, &str, &str)| Contact {
            id: (*id).into(),
            full_name: Some((*name).into()),
            first_name: None,
            push_name: Some((*push).into()),
            saved: true,
        };
        let mut contacts: Vec<Contact> = PEOPLE.iter().map(contact).collect();
        contacts.push(Contact {
            id: STRANGER.into(),
            full_name: None,
            first_name: None,
            push_name: Some("Alex".into()),
            saved: false,
        });
        self.begin_keep();
        let mut chats = self.chats.clone();
        for chat in &mut chats {
            self.complete_chat(chat);
        }
        let mut events = vec![
            Event::Link(LinkStatus::Connected),
            Event::Me { id: ME.into(), lid: None, name: Some("Robin Hale".into()), about: Some("At the lake 🏔️".into()) },
            Event::Contacts(contacts),
            Event::Chats(chats),
            Event::Drafts(vec![(HARBOUR.into(), "Could we also get a table outside?".into())]),
            Event::Presence { id: EMMA.into(), online: true, last_seen: None },
            Event::Presence { id: NOAH.into(), online: false, last_seen: Some(util::now() - 4000) },
        ];
        for (chat, message) in &self.stars {
            events.push(Event::Stars { chat: chat.clone(), ids: vec![message.clone()] });
        }
        events.extend(self.begin_more());
        events
    }

    /// Everybody reads a message in the order they are in the group, one after the other. The last ones only got it, as
    /// long as it is not read by all of them.
    fn receipts(&self, chat: String, message: String) -> MessageReceipts {
        let sent = self.messages.get(&chat).into_iter().flatten().find(|known| known.id == message);
        let (at, all) = sent.map_or((util::now(), false), |sent| (sent.timestamp, matches!(sent.status, Delivery::Read | Delivery::Played)));
        let group = self.chats.iter().find(|known| known.id == chat);
        let people: Vec<String> = group.map(|group| group.participants.iter().filter(|id| *id != ME).cloned().collect()).unwrap_or_default();
        let readers = if all { people.len() } else { people.len().div_ceil(2) };
        let recipients = people
            .into_iter()
            .enumerate()
            .map(|(place, id)| Recipient {
                id,
                expected: true,
                delivered_at: Some(at + 5),
                read_at: (place < readers).then_some(at + 60 + 60 * place as i64),
                played_at: None,
            })
            .collect();
        MessageReceipts { chat, message, recipients }
    }

    fn first_statuses(&self) -> Vec<StatusUpdate> {
        let now = util::now();
        let status = |id: &str, sender: &str, minutes: i64, content, background| StatusUpdate {
            id: id.into(),
            sender: sender.into(),
            sender_name: None,
            timestamp: now - minutes * 60,
            from_me: sender == ME,
            content,
            background,
            viewed: false,
            download_failed: false,
        };
        let picture = |name: &str, caption: &str| Content::Image {
            caption: Some(caption.into()),
            media: media(self.folder.join(name), "image/jpeg", (1200, 900)),
            motion: None,
        };
        vec![
            status("s1", EMMA, 30, picture("cake.jpg", "Lemon cake, second try"), None),
            status("s2", EMMA, 28, Content::text("Now I only need somebody to eat it"), Some(0xff_7a_5c_a8)),
            status("s3", OLIVIA, 300, picture("street.jpg", "Back in town"), None),
        ]
    }

    fn first_communities() -> Vec<CommunityInfo> {
        let group = |id: &str, name: &str, count, default| CommunitySubgroup {
            id: id.into(),
            name: name.into(),
            participant_count: Some(count),
            is_default_sub_group: default,
            is_general_chat: false,
            is_hidden_group: false,
        };
        vec![CommunityInfo {
            id: VILLAGE.into(),
            name: "Riverside neighbours".into(),
            description: Some(
                "Everything between the bridge and the mill\n\n\
                *How we talk here*\n\
                - News for everybody go into the announcements\n\
                - Lost and found, tools to borrow and lifts into town have groups of their own\n\
                - Please write in private if something concerns only one of us\n\n\
                *Who to ask*\n\
                The caretaker is there on weekdays from 8 to 11. For the key of the common room write to \
                Grandma, she also keeps the calendar: https://example.org/riverside"
                    .into(),
            ),
            participant_count: Some(148),
            subgroups: vec![
                group("120363000000000012@g.us", "Bikes and repairs", 41, false),
                group("120363000000000011@g.us", "Announcements", 148, true),
                group("120363000000000014@g.us", "Tools to borrow", 57, false),
                group(CHOIR, "City choir", 32, false),
            ],
        }]
    }

    fn later(&mut self, milliseconds: u64, event: Event) {
        self.waiting.push((Instant::now() + Duration::from_millis(milliseconds), event));
        self.waiting.sort_by_key(|(at, _)| *at);
    }

    pub fn next(&self) -> Option<Duration> {
        self.waiting.first().map(|(at, _)| at.saturating_duration_since(Instant::now()))
    }

    pub fn due(&mut self) -> Option<Event> {
        self.waiting.first().filter(|(at, _)| *at <= Instant::now())?;
        let mut event = self.waiting.remove(0).1;
        // Its ticks were planned when it was sent, it may have been edited since
        if let Event::MessageUpdated(message) = &mut event {
            let (chat, id) = (message.chat.clone(), message.id.clone());
            if let Some(known) = self.message_mut(&chat, &id) {
                let status = message.status;
                **message = known.clone();
                message.status = status;
            }
        }
        // Two that are loaded at once must not bring back the state of each other
        if let Event::Statuses(statuses) = &mut event {
            *statuses = self.extra.statuses_now();
        }
        if let Event::ChatUpdated(chat) = &mut event {
            self.complete_chat(chat);
        }
        Some(event)
    }

    fn message_mut(&mut self, chat: &str, id: &str) -> Option<&mut Message> {
        self.messages.get_mut(chat)?.iter_mut().find(|message| message.id == id)
    }

    fn chat_mut(&mut self, id: &str) -> Option<&mut Chat> {
        self.chats.iter_mut().find(|chat| chat.id == id)
    }

    fn change_chat(&mut self, id: &str, change: impl FnOnce(&mut Chat)) {
        if let Some(chat) = self.chat_mut(id) {
            change(chat);
            let chat = Box::new(chat.clone());
            self.later(60, Event::ChatUpdated(chat));
        }
    }

    fn change_message(&mut self, chat: &str, id: &str, after: u64, change: impl FnOnce(&mut Message)) {
        if let Some(message) = self.message_mut(chat, id) {
            change(message);
            let message = Box::new(message.clone());
            // The list of chats shows the last one
            if self.messages.get(chat).and_then(|known| known.last()).is_some_and(|last| last.id == id)
                && let Some(known) = self.chat_mut(chat)
            {
                known.last = Some(last_of(&message));
                let known = Box::new(known.clone());
                self.later(after, Event::ChatUpdated(known));
            }
            self.later(after, Event::MessageUpdated(message));
        }
    }

    /// Sends a message of ours: a clock, one tick, two ticks, two blue ticks, and then an answer.
    fn send(&mut self, chat: &str, content: Content, reply: Option<String>) {
        self.count += 1;
        let mut message = text(&format!("sent-{}", self.count), chat, ME, util::now(), "");
        message.content = content;
        if let Content::Video { media, seconds, .. } = &mut message.content
            && let Some((picture, (width, height), length)) = media.path.as_deref().and_then(engine::animation::preview)
        {
            (media.width, media.height, *seconds) = (Some(width), Some(height), Some(length));
            message.thumbnail = picture;
        }
        if let Content::Document { media, pages, .. } = &mut message.content
            && let Some(first) = media.path.as_deref().and_then(engine::first_page::read)
        {
            *pages = Some(first.pages);
            message.thumbnail = Some(first.picture);
        }
        message.mentions = std::mem::take(&mut self.mentions);
        message.status = Delivery::Pending;
        message.quoted = reply
            .and_then(|id| self.messages.get(chat)?.iter().find(|message| message.id == id))
            .map(quote);
        self.messages.entry(chat.into()).or_default().push(message.clone());
        let arrived = |message: &Message| Event::Messages {
            chat: message.chat.clone(),
            messages: vec![message.clone()],
            older: false,
            complete: false,
        };
        self.later(0, arrived(&message));
        for (after, status) in [(350, Delivery::Sent), (900, Delivery::Delivered), (1900, Delivery::Read)] {
            message.status = status;
            if let Some(known) = self.message_mut(chat, &message.id) {
                known.status = status;
            }
            self.later(after, Event::MessageUpdated(Box::new(message.clone())));
            let last = last_of(&message);
            if let Some(known) = self.chat_mut(chat) {
                known.last = Some(last);
                known.last_activity = message.timestamp;
                let known = Box::new(known.clone());
                self.later(after, Event::ChatUpdated(known));
            }
        }
        let Some(friend) = self.chats.iter().find(|known| known.id == chat).and_then(|known| {
            if known.is_group() { known.participants.iter().find(|id| *id != ME).cloned() } else { Some(known.id.clone()) }
        }) else {
            return;
        };
        if friend == ME || friend.ends_with("@newsletter") {
            return;
        }
        if matches!(&message.content, Content::Text { text, .. } if text.contains('🎉')) {
            let told = serde_json::json!({
                "chat": chat, "id": message.id, "sender": friend, "emoji": "❤️", "at": util::now() + 3,
            });
            self.change_message(chat, &message.id, 2600, |message| message.reactions.push(reaction(&friend, "❤️")));
            return self.later(2601, Event::More(engine::more::Tell::Event("reaction", told)));
        }
        let words = ["Sounds good 👍", "Haha, really?", "Let me check and get back to you", "Yes!"];
        let mut answer = text(
            &format!("answer-{}", self.count),
            chat,
            &friend,
            util::now() + 5,
            words[self.count as usize % words.len()],
        );
        answer.sender_name = None;
        self.later(
            2600,
            Event::Typing { chat: chat.into(), sender: friend, activity: Some(ChatActivity::Typing) },
        );
        self.later(5200, arrived(&answer));
        if let Some(known) = self.chat_mut(chat) {
            let mut known = known.clone();
            known.last = Some(last_of(&answer));
            known.unread += 1;
            self.later(5200, Event::ChatUpdated(Box::new(known)));
        }
        self.later(5201, Event::Incoming { chat: chat.into(), message: Box::new(answer.clone()), notify: true });
        self.messages.entry(chat.into()).or_default().push(answer);
    }

    fn call(&mut self, chat: String, video: bool, generation: u64) {
        let mut people: Vec<String> = self.chats.iter().find(|known| known.id == chat && known.is_group())
            .map(|group| group.participants.iter().filter(|id| *id != ME).cloned().collect())
            .unwrap_or_default();
        people.truncate(5);
        let mut update = CallUpdate::placing(generation, chat, video);
        for (after, phase) in
            [(500, CallPhase::Dialing), (1100, CallPhase::Ringing), (3500, CallPhase::Connecting), (4200, CallPhase::Active)]
        {
            update.phase = phase;
            if !people.is_empty() {
                // One after the other picks up, the last one never does
                let joined = if phase == CallPhase::Active { people.len() - 1 } else { 0 };
                let participants = people.iter().enumerate()
                    .map(|(at, id)| Participant { id: id.clone(), joined: at < joined, video: video && at < joined && at < 2 })
                    .collect();
                update.group = Some(GroupCall { participants, ..GroupCall::default() });
            }
            if phase == CallPhase::Active {
                update.started = Some(Instant::now() + Duration::from_millis(after));
                update.remote_video = video && people.is_empty();
            }
            self.later(after, Event::Call(Box::new(update.clone())));
        }
        self.running = Some(update);
        self.call_pictures(4300);
    }

    /// What the cameras of the call see: somebody in front of a wall, in another colour for everybody.
    fn call_pictures(&mut self, after: u64) {
        let Some(call) = &self.running else { return };
        let seen = |seed: usize| {
            let (width, height) = (640_usize, 360_usize);
            let wall = [[52, 86, 104], [122, 84, 60], [74, 96, 68], [98, 70, 110]][seed % 4];
            let mut pixels = Vec::with_capacity(width * height * 4);
            for y in 0..height {
                for x in 0..width {
                    let (from_middle, down) = (x as f32 - 320.0, y as f32);
                    let head = from_middle.powi(2) + (down - 150.0).powi(2) < 62.0_f32.powi(2);
                    let body = (from_middle / 1.25).powi(2) + (down - 372.0).powi(2) < 140.0_f32.powi(2);
                    let light = 1.25 - down / 720.0;
                    let point = if head { [224, 178, 148] } else if body { [40, 60, 90 + 30 * (seed % 4) as u8] } else { wall };
                    pixels.extend(point.map(|part: u8| (f32::from(part) * light).min(255.0) as u8));
                    pixels.push(255);
                }
            }
            std::sync::Arc::new(egui::ColorImage::from_rgba_unmultiplied([width, height], &pixels))
        };
        let mut pictures = Vec::new();
        if call.camera_on {
            pictures.push((Some(seen(0)), None, None));
        }
        if call.remote_video {
            pictures.push((None, Some(seen(1)), None));
        }
        for (at, person) in call.group.iter().flat_map(|group| &group.participants).enumerate() {
            if person.video {
                pictures.push((None, Some(seen(at + 1)), Some(person.id.clone())));
            }
        }
        for (local, remote, from) in pictures {
            self.later(after, Event::CallVideo { local, remote, from });
        }
    }

    /// The call beside the running one takes its place, or goes away.
    fn answer_second(&mut self, on: bool) {
        self.later(50, Event::More(engine::more::Tell::SecondCall(None)));
        let Some(mut second) = self.second.take().filter(|_| on) else { return };
        if let Some(mut first) = self.running.take() {
            first.phase = CallPhase::Ended;
            self.later(60, Event::Call(Box::new(first)));
        }
        self.later(70, Event::Call(Box::new(second.clone())));
        second.phase = CallPhase::Active;
        second.started = Some(Instant::now() + Duration::from_millis(300));
        self.later(300, Event::Call(Box::new(second.clone())));
        self.running = Some(second);
    }

    fn change_call(&mut self, change: impl FnOnce(&mut CallUpdate)) {
        if let Some(call) = self.running.as_mut() {
            change(call);
            let call = Box::new(call.clone());
            self.later(20, Event::Call(call));
        }
    }

    pub fn answer(&mut self, command: Command) {
        if self.lose {
            let lost = match &command {
                Command::SendFiles { chat, .. } => Some((chat, "A file")),
                Command::SendVoice { chat, .. } => Some((chat, "Voice message")),
                Command::SendGif { chat, .. } => Some((chat, "GIF")),
                Command::SendSticker { chat, .. } => Some((chat, "Sticker")),
                _ => None,
            };
            if let Some((chat, name)) = lost {
                self.lose = false;
                let (chat, name, error) = (chat.clone(), name.to_owned(), "The connection was lost".to_owned());
                let lost = engine::more::Tell::UploadFailed { files: Box::new(command), chat, name, error };
                return self.later(300, Event::More(lost));
            }
        }
        match command {
            Command::LoadChat { chat, before } => {
                let messages = self.messages.get(&chat).cloned().unwrap_or_default();
                let messages = if before.is_some() { Vec::new() } else { messages };
                self.tell_chat(&chat);
                self.later(0, Event::Messages { chat, messages, older: before.is_some(), complete: true });
            }
            Command::FetchOlder { chat, .. } => {
                self.later(400, Event::OlderFetched { chat, more: false, silent: false });
            }
            Command::LoadPins(chat) => {
                let items = self.pins.iter().filter(|pin| pin.chat == chat).cloned().collect();
                self.later(0, Event::Pins { chat, items });
            }
            Command::SetMessagePinned { chat, message, duration } => {
                self.pins.retain(|pin| pin.id != message);
                if let Some(duration) = duration && let Some(found) = self.message_mut(&chat, &message).cloned() {
                    self.pins.push(Pinned {
                        chat: chat.clone(),
                        id: message.clone(),
                        pinned_at: util::now(),
                        expires_at: util::now() + duration.secs(),
                        text: found.summary(),
                        from_me: found.from_me,
                        sent_at: found.timestamp,
                        pinner: Pinner::here(),
                    });
                }
                self.later(80, Event::PinChanged { chat, message, duration });
            }
            Command::MarkPlayed { chat, message, .. } => {
                self.change_message(&chat, &message, 20, |message| message.status = Delivery::Played);
            }
            Command::SendText { chat, text, quoting, mentions, .. } => {
                self.mentions = mentions
                    .into_iter()
                    .map(|id| engine::model::MentionRef { user: id.split('@').next().unwrap_or_default().into(), id })
                    .collect();
                let ring = text == "Call me";
                self.send(&chat, Content::text(text), quoting.map(|quoting| quoting.id));
                if ring {
                    self.ring();
                }
            }
            Command::SendVoice { chat, samples, view_once, .. } => {
                let content = Script::voice(&self.folder, (samples.len() / 48_000) as u32, 3);
                self.send(&chat, if view_once { once(&content) } else { content }, None);
            }
            Command::CreatePoll { chat, draft } => {
                let state = PollState {
                    selectable: draft.selectable(),
                    counts: vec![0; draft.options.len()],
                    can_vote: true,
                    history_complete: true,
                    ..PollState::default()
                };
                self.send(&chat, Content::Poll { question: draft.question, options: draft.options, state }, None);
            }
            Command::VotePoll { chat, message, choices } => {
                self.change_message(&chat, &message, 150, |message| {
                    let Content::Poll { state, .. } = &mut message.content else { return };
                    for old in std::mem::replace(&mut state.selected, choices.clone()) {
                        state.counts[old] -= 1;
                    }
                    for choice in &choices {
                        state.counts[*choice] += 1;
                    }
                    state.votes.retain(|vote| !vote.from_me);
                    let me = PollVoter { id: ME.into(), name: String::new(), from_me: true, timestamp: util::now(), choices };
                    state.votes.push(me);
                });
                self.later(150, Event::PollVoted { chat, message, error: None });
            }
            Command::EditText { chat, id, text, .. } => {
                self.keep_version(&chat, &id, &text);
                self.change_message(&chat, &id, 50, |message| {
                    message.content = Content::text(text);
                    message.edited = true;
                });
            }
            Command::Revoke { chat, id } => {
                self.change_message(&chat, &id, 50, |message| message.content = Content::Revoked);
            }
            Command::DeleteLocal { chat, id } => {
                if let Some(messages) = self.messages.get_mut(&chat) {
                    messages.retain(|message| message.id != id);
                }
                self.later(30, Event::MessageDeleted { chat, id });
            }
            Command::React { chat, message, emoji } => self.change_message(&chat, &message, 30, |message| {
                message.reactions.retain(|reaction| !reaction.from_me);
                if !emoji.is_empty() {
                    message.reactions.push(reaction(ME, &emoji));
                }
            }),
            Command::SetStar { chat, message, starred } => {
                let key = (chat.clone(), message.clone());
                if starred {
                    self.stars.insert(key);
                } else {
                    self.stars.remove(&key);
                }
                self.later(30, Event::StarChanged { chat, message, starred, local: true });
            }
            Command::LoadStarred => {
                let list = self
                    .stars
                    .iter()
                    .filter_map(|(chat, id)| self.messages.get(chat)?.iter().find(|message| message.id == *id))
                    .map(|message| Starred { message: message.clone(), starred_at: message.timestamp })
                    .collect();
                self.later(0, Event::StarredList(list));
            }
            Command::LoadStarredIn { chat } => {
                let known = self.messages.get(&chat).into_iter().flatten();
                let list = known
                    .rev()
                    .filter(|message| self.stars.contains(&(chat.clone(), message.id.clone())))
                    .map(|message| Starred { message: message.clone(), starred_at: message.timestamp })
                    .collect();
                self.later(0, Event::StarredInChat { chat, list });
            }
            Command::MarkRead { chat, .. } => self.change_chat(&chat, |chat| {
                chat.unread = 0;
                chat.marked_unread = false;
                chat.unread_mention = None;
            }),
            Command::SetPinned(chat, on) => self.change_chat(&chat, |chat| {
                chat.pinned = on;
                chat.archived &= !on;
            }),
            Command::SetArchived(chat, on) => self.change_chat(&chat, |chat| {
                chat.archived = on;
                chat.pinned &= !on;
            }),
            Command::SetMuted(chat, until) => self.change_chat(&chat, |chat| chat.muted_until = until),
            Command::SetFavorite(chat, on) => self.change_chat(&chat, |chat| chat.favorite = on),
            Command::SetDisappearingTimer { chat, seconds } => {
                self.change_chat(&chat, |chat| chat.ephemeral_expiration = Some(seconds));
            }
            Command::SetGroupName { chat, name } => self.change_chat(&chat, |chat| chat.name = name),
            Command::SetGroupDescription { chat, description } => {
                self.change_chat(&chat, |chat| chat.group_description = Some(description));
            }
            Command::DeleteChat(chat) => self.later(60, Event::ChatRemoved { chat }),
            Command::ClearChat(chat) => self.clear_chat(chat, false),
            Command::SearchMessages { query } => {
                let key = query.to_lowercase();
                let mut messages: Vec<Message> = self
                    .messages
                    .values()
                    .flatten()
                    .filter(|message| message.text_matching(&key).is_some())
                    .cloned()
                    .collect();
                messages.sort_by_key(|message| std::cmp::Reverse(message.timestamp));
                self.later(20, Event::SearchHits { query, messages });
            }
            Command::SearchChatMessages { chat, query, from, until, request, .. } => {
                let key = query.to_lowercase();
                let mut messages: Vec<Message> = self.messages.get(&chat).cloned().unwrap_or_default();
                messages.retain(|message| message.text_matching(&key).is_some());
                messages.reverse();
                self.later(20, Event::ChatHits { chat, query, from, until, request, messages, truncated: false });
            }
            Command::ListChatShared { chat, request } => {
                let rows = self.messages.get(&chat).cloned().unwrap_or_default();
                let result = Ok(ChatMedia::collect(chat, rows, 200));
                self.later(20, Event::ChatShared { request, result });
            }
            Command::LoadChatMedia { chat, around } => {
                let items = self.messages.get(&chat).into_iter().flatten().flat_map(MediaItem::of_message).collect();
                self.later(0, Event::ChatMedia { chat, around, items });
            }
            Command::FetchAvatar { id, full, .. } => {
                let name = PEOPLE.iter().find(|(known, _, _)| *known == id).map(|(_, _, push)| push.to_lowercase());
                let name = match id.as_str() {
                    HIKE | second::WORK => Some("lake".into()),
                    ME => Some("street".into()),
                    FAMILY => Some("dinner".into()),
                    // Not everybody has a picture
                    HARBOUR | LIAM | SAM => None,
                    _ => name,
                };
                let path = name.map(|name| self.folder.join(format!("{name}.jpg"))).filter(|path| path.exists());
                self.later(0, Event::Avatar { id, full, path, changed: false });
            }
            Command::LoadCallLog => {
                let mut calls: Vec<Message> = self
                    .messages
                    .values()
                    .flatten()
                    .filter(|message| matches!(message.content, Content::Call { .. }))
                    .cloned()
                    .collect();
                calls.sort_by_key(|call| std::cmp::Reverse(call.timestamp));
                self.later(0, Event::CallLog { entries: calls, session: 0 });
            }
            Command::LoadStatuses => self.statuses_changed(),
            Command::RefreshCommunities => {
                let communities = self.extra.communities.clone();
                self.later(0, Event::Communities(communities));
            }
            Command::SendStatusText { attempt, text, background } => {
                self.post_status(attempt, Content::text(text), Some(background));
            }
            Command::SendStatusImage { attempt, path, caption } => {
                let content = Content::Image { caption, media: media(path, "image/jpeg", (1200, 900)), motion: None };
                self.post_status(attempt, content, None);
            }
            Command::FetchStatusMedia { id } => self.load_status(&id),
            Command::DownloadMotion { chat, message } => {
                let result = self.any_clip().ok_or_else(|| "This photo has no clip".into());
                self.later(400, Event::Motion { chat, message, result });
            }
            Command::SearchGifs { query, offset, request, .. } => self.answer_gifs(query, offset, request),
            Command::More(engine::more::Ask::ImportStickers { .. }) => self.answer_sticker(command),
            Command::More(ask) => {
                if let Some(ask) = self.answer_keep(ask) {
                    self.answer_more(ask);
                }
            }
            Command::WatchReceipts(Some((chat, message))) => {
                let receipts = self.receipts(chat, message);
                self.later(30, Event::Receipts(receipts));
            }
            Command::FetchAccountPrivacy => {
                let demo = engine::privacy::Snapshot::demo();
                let values = engine::privacy::PrivacyKind::ALL
                    .into_iter()
                    .filter_map(|kind| Some((kind, self.extra.privacy.get(&kind).copied().or_else(|| demo.get(kind))?)))
                    .collect();
                self.later(80, Event::AccountPrivacy { values, failed: false });
            }
            Command::SetAccountPrivacy { kind, choice } => {
                use engine::privacy::{PrivacyChoice, PrivacyKind};
                self.extra.privacy.insert(kind, choice);
                if kind == PrivacyKind::ReadReceipts {
                    self.later(200, Event::ReceiptsPrivacy { disabled: choice == PrivacyChoice::Nobody });
                }
                self.later(200, Event::AccountPrivacySaved { kind });
            }
            Command::StartCall { chat, video, generation, .. } => self.call(chat, video, generation),
            Command::CreateGroup { request, subject, members, .. } => {
                let id = format!("{}@g.us", util::now());
                self.add(&id, &subject, |_| {}, |chat| {
                    chat.last_activity = util::now();
                    chat.participants = members.into_iter().chain([ME.to_owned()]).collect();
                    chat.admin = true;
                    let settings = GroupSettings { super_admins: vec![ME.into()], members_add: true, ..GroupSettings::default() };
                    chat.group_settings = Some(settings);
                });
                let chat = self.chats.last().expect("just added").clone();
                self.later(300, Event::ChatUpdated(Box::new(chat)));
                let created = engine::new_group::Created { chat: id, unadded: Vec::new() };
                self.later(320, Event::GroupCreated { request, result: Ok(created) });
            }
            Command::HangupCall | Command::DeclineCall => {
                self.waiting.retain(|(_, event)| !matches!(event, Event::Call(_)));
                self.running = self.second.take();
                if let Some(second) = self.running.clone() {
                    self.later(50, Event::More(engine::more::Tell::SecondCall(None)));
                    self.later(60, Event::Call(Box::new(second)));
                }
            }
            Command::RefreshCallDevices => {
                let sound = |id: &str, label: &str| engine::calls::AudioDevice { id: id.into(), label: label.into() };
                let devices = engine::calls::DeviceList {
                    microphones: vec![sound("laptop", "Built-in microphone"), sound("headset", "Headset")],
                    speakers: vec![sound("laptop", "Built-in speakers"), sound("headset", "Headset")],
                    cameras: vec![engine::calls::CameraDevice { id: "laptop".into(), label: "Built-in camera".into() }],
                };
                self.later(20, Event::CallDevices(Box::new(devices)));
            }
            Command::AnswerCall => {
                if let Some(mut update) = self.running.take() {
                    update.phase = CallPhase::Accepted;
                    self.later(50, Event::Call(Box::new(update.clone())));
                    update.phase = CallPhase::Active;
                    update.started = Some(Instant::now());
                    update.remote_video = update.video;
                    update.camera_on = update.video;
                    self.later(600, Event::Call(Box::new(update.clone())));
                    self.running = Some(update);
                    self.call_pictures(620);
                }
            }
            Command::SetCallMuted(on) => self.change_call(|call| call.muted = on),
            Command::SetCallSpeakerMuted(on) => self.change_call(|call| call.speaker_muted = on),
            Command::SetCallCamera(on) => {
                self.change_call(|call| call.camera_on = on);
                self.call_pictures(40);
            }
            Command::SetCallMicrophone(id) => self.change_call(|call| call.microphone = id),
            Command::SetCallSpeaker(id) => self.change_call(|call| call.speaker = id),
            Command::SetCallCameraDevice(id) => self.change_call(|call| call.camera = id),
            Command::Forward { from_chat, messages, to_chats } => {
                let contents: Vec<Content> = messages
                    .iter()
                    .filter_map(|id| self.message_mut(&from_chat, id).map(|message| message.content.clone()))
                    .collect();
                for chat in to_chats {
                    for content in &contents {
                        self.send(&chat, content.clone(), None);
                    }
                }
            }
            Command::MarkUnread(chat) => self.change_chat(&chat, |chat| chat.marked_unread = true),
            Command::PairWithPhone(phone) => {
                let code = LinkStatus::Unlinked {
                    qr: None,
                    pair_code: Some("K7WX-3MPD".into()),
                    pairing_phone: Some(phone),
                };
                self.later(300, Event::Link(code));
                if self.is_second() {
                    self.link_second();
                }
            }
            Command::Unlink => {
                self.kind = Kind::Unlinked;
                self.later(200, Event::Link(LinkStatus::LoggedOut));
                for event in self.beginning() {
                    self.later(600, event);
                }
            }
            Command::Download { chat, message, .. } => {
                let lost = self.extra.gone.contains_key(&message) && std::mem::take(&mut self.lose);
                let path = if lost { None } else { self.extra.gone.remove(&message) };
                let known = self.messages.values_mut().flatten().find(|known| known.id == message);
                if let Some(media) = known.and_then(|known| known.content.media_mut()) {
                    media.path = path.clone().or(media.path.take());
                }
                // Without a file it is one that WhatsApp's servers forgot, and the phone too
                let wait = if path.is_none() { 2500 } else { 700 };
                if path.is_none() {
                    self.later(300, Event::More(engine::more::Tell::AskingPhone(message.clone())));
                }
                let result = path.ok_or_else(|| "No longer available on WhatsApp's servers or on your phone".into());
                self.later(wait, Event::Media { card: None, chat, message, result });
            }
            Command::ClearMediaCache { token } => {
                for message in self.messages.values_mut().flatten() {
                    if let Some(path) = message.content.media_mut().and_then(|media| media.path.take()) {
                        self.extra.gone.insert(message.id.clone(), path);
                    }
                }
                self.later(300, Event::StorageStats { stats: Some(Default::default()), token, cleared: true });
            }
            Command::LoadStorageStats { token } => {
                let stats = engine::model::StorageStats {
                    images: 412,
                    image_bytes: 96_000_000,
                    videos: 31,
                    video_bytes: 540_000_000,
                    stickers: 58,
                    sticker_bytes: 4_100_000,
                    other: 12,
                    other_bytes: 18_000_000,
                };
                self.later(50, Event::StorageStats { stats: Some(stats), token, cleared: false });
            }
            Command::PreviewInvite(target) => {
                let result = Ok(engine::model::InviteInfo {
                    id: "120363000000000099@g.us".into(),
                    subject: "Board game nights".into(),
                    description: Some("Every second Friday".into()),
                    members: Some(23),
                    approval: false,
                });
                self.later(200, Event::InvitePreview { target, result });
            }
            command => self.answer_people(command),
        }
    }

    fn clear_chat(&mut self, chat: String, delete_starred: bool) {
        let stars = &self.stars;
        let mut kept_starred = false;
        if let Some(messages) = self.messages.get_mut(&chat) {
            messages.retain(|message| !delete_starred && stars.contains(&(chat.clone(), message.id.clone())));
            kept_starred = !messages.is_empty();
        }
        self.later(60, Event::ChatCleared { chat, through: util::now(), delete_starred, kept_starred });
    }

    pub fn transcribe(&mut self, id: &str) {
        let mut text = "Hi, it's me! I looked at the timetable again, and the train at ten past eight is the better one. \
                        We would be at the station by twenty to ten, that leaves plenty of time for a coffee before we \
                        start. Let me know if that works for you."
            .to_owned();
        // Somebody who talks for longer also says more
        let message = self.messages.values().flatten().find(|message| message.id == id);
        let long = message.is_some_and(|message| matches!(message.content, Content::Audio { seconds: Some(40..), .. }));
        if long {
            text += " Oh, and before I forget it: the weather is supposed to turn in the afternoon, so please take a rain \
                     jacket with you, even if it looks nice in the morning. I'll bring the big thermos and the sandwiches. \
                     If you still have the map from last year, put it in your bag as well, there is hardly any signal \
                     behind the second bridge. Liam wants to come along to the lake and go home from there, because he has \
                     to work in the evening. So we could take the short way first and decide at the hut whether we go on \
                     to the top. That's all, I think. See you on Saturday!";
        }
        let times = (0..text.split_whitespace().count() as u32).map(|at| at * if long { 2 } else { 4 }).collect();
        self.later(2000, Event::Transcripts(vec![(id.to_owned(), Spoken { text, times })]));
    }

    pub fn stop_transcribing(&mut self, id: &str) {
        self.waiting.retain(|(_, event)| !matches!(event, Event::Transcripts(list) if list.iter().any(|(known, _)| known == id)));
    }

    /// A friend calls, for pictures of the call window.
    pub fn ring(&mut self) {
        if self.running.is_some() {
            let mut second = CallUpdate::placing(engine::calls::next_generation(), NOAH.into(), false);
            second.direction = CallDirection::Incoming;
            second.phase = CallPhase::Incoming;
            self.second = Some(second.clone());
            return self.later(100, Event::More(engine::more::Tell::SecondCall(Some(Box::new(second)))));
        }
        let caller = if self.is_second() { second::PRIYA } else { EMMA };
        let mut update = CallUpdate::placing(engine::calls::next_generation(), caller.into(), true);
        update.direction = CallDirection::Incoming;
        update.phase = CallPhase::Incoming;
        self.later(400, Event::Call(Box::new(update.clone())));
        self.running = Some(update);
    }
}

fn last_of(message: &Message) -> LastMessage {
    let (full, labelled) = engine::more::preview(&message.content);
    LastMessage {
        from_me: message.from_me,
        sender: message.sender.clone(),
        sender_name: message.sender_name.clone(),
        summary: message.summary(),
        full,
        labelled,
        missed_call: message.content.is_missed_call(),
        status: message.status,
    }
}
