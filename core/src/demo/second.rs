//! A second made-up account. It is there once "Add account" was chosen and a phone number was entered.

use super::*;

pub(super) const WORK: &str = "491700000002@s.whatsapp.net";
pub(super) const PRIYA: &str = "447700900120@s.whatsapp.net";
const BEN: &str = "447700900121@s.whatsapp.net";
const DESK: &str = "447700900122@s.whatsapp.net";
const PROJECT: &str = "120363000000000040@g.us";

impl Demo {
    /// Whether this is the account that was added.
    pub(super) fn is_second(&self) -> bool {
        self.kind == Kind::Added
    }

    /// The phone took the code.
    pub(super) fn link_second(&mut self) {
        self.add(
            PROJECT,
            "Alder Street",
            |s| {
                s.say(1510, BEN, "The plans for the second floor are in");
                s.say(1500, ME, "Great, I'll look at them tomorrow morning");
                s.say(42, PRIYA, "Can we move the meeting to three?");
            },
            |chat| {
                chat.participants = [PRIYA, BEN, WORK].map(str::to_owned).to_vec();
                chat.unread = 1;
            },
        );
        self.add(
            PRIYA,
            "Priya Nair",
            |s| {
                s.say(200, PRIYA, "Did you get the keys?");
                s.say(190, ME, "Yes, they are at the front desk");
            },
            |_| {},
        );
        self.add(DESK, "Front desk", |s| _ = s.say(2900, DESK, "A parcel arrived for you"), |_| {});
        let contact = |(id, name): (&str, &str)| Contact {
            id: id.into(),
            full_name: Some(name.into()),
            first_name: None,
            push_name: None,
            saved: true,
        };
        let events = [
            Event::Link(LinkStatus::Connected),
            Event::Me { id: WORK.into(), lid: None, name: Some("Robin at work".into()), about: Some("Mon to Thu".into()) },
            Event::Contacts([(PRIYA, "Priya Nair"), (BEN, "Ben Okafor"), (DESK, "Front desk")].map(contact).to_vec()),
            Event::Chats(self.chats.clone()),
        ];
        for event in events {
            self.later(1500, event);
        }
    }
}
