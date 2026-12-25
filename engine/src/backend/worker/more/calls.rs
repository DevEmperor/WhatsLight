//! What a running call can do beyond talking: raised hands, reactions, more people, and the waiting room of a call link.

use serde_json::json;
use whatsapp_rust::types::call::{CallAction, IncomingCall};
use whatsapp_rust::voip::{CallEvent, CallHandle};

use super::*;
use crate::calls::{Call, CallOutcome, CallUpdate};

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

    pub(super) fn share_screen(&mut self, on: bool) {
        if !on {
            return self.voice().ask(Ask::ScreenChosen { on: false });
        }
        if self.running_call().is_none() || self.more.screen.is_some() {
            return;
        }
        let voice = self.voice();
        tokio::spawn(async move {
            match crate::screen::choose().await {
                Ok(session) => {
                    voice.ask(Ask::ScreenChosen { on: true });
                    session.ended().await;
                    voice.ask(Ask::ScreenChosen { on: false });
                }
                // Nobody chose anything
                Err(error) if error.is_empty() => {}
                Err(error) => voice.sorry("Could not share the screen", error),
            }
        });
    }

    /// Puts the screen in the place of the camera, or the camera back into its own.
    pub(in crate::backend::worker) async fn screen_chosen(&mut self, on: bool) {
        let screen = Some(crate::screen::DEVICE.to_owned());
        let before = self.more.screen.take();
        let Some(runtime) = self.call.as_mut() else { return crate::screen::stop().await };
        let mut done = Ok(());
        if on {
            let before = (runtime.call.selections().2, runtime.call.update().camera_on);
            let camera_on = before.1;
            self.more.screen = Some(before);
            done = runtime.call.set_camera_device(screen).await.map(|_| ());
            if done.is_ok() && !camera_on {
                done = if runtime.call.is_video() {
                    runtime.call.set_camera(true).await.map(|_| ())
                } else {
                    let screen = runtime.call.selections().2;
                    runtime.call.upgrade_to_video(screen).await.map(|frames| {
                        if frames.is_some() {
                            runtime.frames = frames;
                        }
                    })
                };
            }
            if let (Ok(()), Some(handle)) = (&done, runtime.call.handle())
                && let Err(error) = handle.start_screen_share(None).await
            {
                // The picture is sent all the same, only named wrongly
                log::warn!("[CALL] the others were not told about the screen: {error}");
            }
        } else if let Some((camera, was_on)) = before {
            if let Some(handle) = runtime.call.handle()
                && let Err(error) = handle.stop_screen_share().await
            {
                log::warn!("[CALL] the others were not told that the screen is gone: {error}");
            }
            if !was_on {
                let _ = runtime.call.set_camera(false).await;
            }
            let _ = runtime.call.set_camera_device(camera).await;
        }
        let update = runtime.call.update();
        self.emit_call(update);
        if let Err(error) = &done {
            log::error!("[CALL] the screen could not be shown: {error}");
            self.sorry("Could not share the screen", error);
            self.voice().ask(Ask::ScreenChosen { on: false });
        }
        if !on {
            crate::screen::stop().await;
        }
        self.tell(Tell::Event("call_screen", json!({"person": "me", "on": on && done.is_ok()})));
    }

    /// Lets a call ring beside the running one. False if one does already.
    pub(in crate::backend::worker) fn hold_second_call(&mut self, incoming: &IncomingCall, chat: ChatId) -> bool {
        if self.more.second.is_some() {
            return false;
        }
        let video = crate::calls::offer_is_video(&incoming.action);
        let mut call = Call::ringing(chat, Box::new(incoming.clone()), video);
        call.prefer_devices(&self.preferred_devices);
        log::info!("[CALL] a second call rings call_id={}", call.call_id());
        let update = self.canonical_call(call.update());
        self.more.second = Some(call);
        self.tell(Tell::SecondCall(Some(Box::new(update))));
        true
    }

    /// Files the second call as soon as it is over.
    fn second_call_changed(&mut self, update: Option<CallUpdate>) {
        let Some(update) = update.filter(|update| !update.phase.is_live()) else { return };
        if let Some(call) = self.more.second.take() {
            let update = self.canonical_call(update);
            self.file_finished_call(&call, &update);
            self.tell(Tell::SecondCall(None));
        }
    }

    /// Whether the second call is meant.
    pub(in crate::backend::worker) fn second_call_signaling(&mut self, action: &CallAction) -> bool {
        let Some(call) = self.more.second.as_mut().filter(|call| call.call_id() == action.call_id()) else {
            return false;
        };
        let update = call.signaling(action);
        self.second_call_changed(update);
        true
    }

    /// Like `call_resolved` for the second call.
    pub(in crate::backend::worker) fn second_call_resolved(
        &mut self,
        call_id: &str,
        elsewhere: Option<CallOutcome>,
    ) -> bool {
        let Some(call) = self.more.second.as_mut().filter(|call| call.call_id() == call_id) else { return false };
        let update = call.resolved_elsewhere(elsewhere);
        self.second_call_changed(update);
        true
    }

    pub(in crate::backend::worker) fn let_lapsed_second_call_go(&mut self) {
        let now = std::time::Instant::now();
        let update = self.more.second.as_mut().filter(|call| call.ring_lapsed(now)).and_then(Call::lapse_ring);
        self.second_call_changed(update);
    }

    /// The running call is over, so the second one rings alone now.
    pub(in crate::backend::worker) fn second_call_moves_up(&mut self) {
        if let Some(call) = self.more.second.take() {
            let update = call.update();
            self.tell(Tell::SecondCall(None));
            self.call = Some(super::super::calls::CallRuntime::new(call, None));
            self.emit_call(update);
        }
    }

    pub(in crate::backend::worker) async fn answer_second_call(&mut self, on: bool) {
        if self.more.second.is_none() {
            return;
        }
        if on {
            // Ending the first one moves the second one up
            self.hangup_call().await;
            return self.answer_call().await;
        }
        let Some(client) = self.client.clone() else { return };
        let Some(call) = self.more.second.as_mut() else { return };
        match call.decline(&client).await {
            Ok(()) => {
                let update = call.update();
                self.second_call_changed(Some(update));
            }
            Err(error) => {
                log::error!("[CALL] could not decline the second call: {error}");
                self.sorry("Could not decline the call", error);
            }
        }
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
