//! What a running call can do beyond talking: raised hands, reactions, more people, and the waiting room of a call link.

use serde_json::json;
use whatsapp_rust::voip::{CallEvent, CallHandle};

use super::*;

impl Worker {
    fn running_call(&self) -> Option<Arc<CallHandle>> {
        let handle = self.call.as_ref().and_then(|runtime| runtime.call.handle());
        if handle.is_none() {
            self.sorry("Not possible", "There is no call");
        }
        handle
    }

    pub(super) fn create_call_link(&mut self, video: bool) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        self.in_background("Could not create the call link", async move {
            let link = client.voip().create_call_link(messages::link_media(video)).await?;
            voice.tell(Tell::Event("call_link", json!({"link": link.url(), "video": video})));
            Ok::<_, whatsapp_rust::CallError>(())
        });
    }

    pub(super) fn raise_hand(&mut self, on: bool) {
        let Some(call) = self.running_call() else { return };
        let voice = self.voice();
        self.in_background("Could not raise your hand", async move {
            call.set_hand_raised(on).await?;
            voice.tell(Tell::Event("call_hand", json!({"person": "me", "on": on})));
            Ok::<_, whatsapp_rust::CallError>(())
        });
    }

    pub(super) fn call_reaction(&mut self, emoji: &str) {
        let Some(call) = self.running_call() else { return };
        match call.send_reaction(emoji) {
            Ok(()) => self.tell(Tell::Event("call_reaction", json!({"person": "me", "emoji": emoji}))),
            Err(error) => self.sorry("Could not send the reaction", error),
        }
    }

    pub(super) fn add_to_call(&mut self, people: &[ChatId]) {
        let Some(call) = self.running_call() else { return };
        let there: Vec<ChatId> = self
            .call
            .as_ref()
            .and_then(|runtime| runtime.call.group_people())
            .unwrap_or_default()
            .iter()
            .filter_map(|id| id.parse::<Jid>().ok())
            .map(|jid| self.canonical(&jid))
            .collect();
        let people: Vec<(Jid, bool)> =
            people.iter().filter_map(|id| Some((Self::jid_of(id)?, there.contains(id)))).collect();
        let voice = self.voice();
        self.in_background("Could not add everybody to the call", async move {
            for (person, known) in people {
                if known {
                    call.ring_participant(&person).await?;
                } else {
                    call.invite_participant(&person).await?;
                }
            }
            voice.done("They are being called");
            Ok::<_, whatsapp_rust::CallError>(())
        });
    }

    pub(super) fn admit_to_call(&mut self, person: &str, on: bool) {
        let Some((call, jid)) = self.running_call().zip(Self::jid_of(person)) else { return };
        self.in_background("Could not answer the request", async move {
            if on { call.admit_waiting_user(&jid).await } else { call.deny_waiting_user(&jid).await }
        });
    }

    pub(super) fn call_approval(&mut self, on: bool) {
        let Some(call) = self.running_call() else { return };
        self.in_background("Could not change the waiting room", async move { call.set_approval_required(on).await });
    }

    /// Passes on what others do in the call.
    pub(in crate::backend::worker) fn more_call_event(&self, event: &CallEvent) {
        let (name, data) = match event {
            CallEvent::HandRaised { participant, raised } => {
                ("call_hand", json!({"person": self.canonical(participant), "on": raised}))
            }
            CallEvent::Reaction { participant, emoji, removed, .. } => {
                let emoji = emoji.as_deref().filter(|_| !removed).unwrap_or_default();
                ("call_reaction", json!({"person": self.canonical(participant), "emoji": emoji}))
            }
            CallEvent::PeerMuteChanged { participant, muted } => {
                ("call_muted", json!({"person": self.canonical(participant), "on": muted}))
            }
            CallEvent::ScreenShareChanged { participant, screen_share } => {
                let on = screen_share.state == whatsapp_rust::types::group_call::ScreenShareState::Started;
                ("call_screen", json!({"person": self.canonical(participant), "on": on}))
            }
            CallEvent::WaitingRoomUpdated(room) => {
                let people: Vec<ChatId> =
                    room.users.iter().map(|user| self.canonical(user.pn.as_ref().unwrap_or(&user.jid))).collect();
                ("call_waiting", json!({"on": room.enabled, "admin": room.is_admin, "people": people}))
            }
            _ => return,
        };
        self.tell(Tell::Event(name, data));
    }
}
