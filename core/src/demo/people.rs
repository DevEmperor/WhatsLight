//! Made-up answers about people and groups: contacts, blocking, members, permissions, invites, status and export.

use engine::group_admin::{Added, InviteLink, MemberChange, Permission};

use super::*;

/// What the made-up account knows about people besides their chats.
#[derive(Default)]
pub(super) struct People {
    blocked: HashSet<String>,
    links: u32,
}

impl Demo {
    #[allow(clippy::too_many_lines)]
    pub(super) fn answer_people(&mut self, command: Command) {
        match command {
            Command::AddGroupMembers { chat, members } => {
                self.change_chat(&chat, |chat| chat.participants.extend(members.iter().cloned()));
                let added = Added { chat: chat.clone(), added: members, refused: Vec::new() };
                self.later(150, Event::GroupMembersAdded { chat, result: Ok(added) });
            }
            Command::ChangeGroupMember { chat, member, change } => {
                self.change_chat(&chat, |chat| {
                    let settings = chat.group_settings.get_or_insert_default();
                    settings.admins.retain(|id| *id != member);
                    match change {
                        MemberChange::Promote => settings.admins.push(member.clone()),
                        MemberChange::Demote => {}
                        MemberChange::Remove => chat.participants.retain(|id| *id != member),
                    }
                });
                self.later(150, Event::GroupMemberChanged { chat, member, change, result: Ok(()) });
            }
            Command::SetGroupPermission { chat, permission, members } => {
                self.change_chat(&chat, |chat| {
                    let settings = chat.group_settings.get_or_insert_default();
                    match permission {
                        Permission::EditInfo => chat.info_locked = Some(!members),
                        Permission::SendMessages => settings.announce = !members,
                        Permission::AddMembers => settings.members_add = members,
                        Permission::ApproveMembers => settings.approval = members,
                    }
                });
                self.later(80, Event::GroupPermissionSaved { chat, permission, result: Ok(()) });
            }
            Command::GroupInviteLink { chat, reset } => {
                self.people.links += u32::from(reset);
                let link = InviteLink::new(format!("https://chat.whatsapp.com/Demo{}Link", self.people.links));
                self.later(200, Event::GroupInviteLink { chat, reset, result: Ok(link.expect("a valid link")) });
            }
            Command::SetGroupPicture { chat, jpeg } => {
                self.people.links += 1;
                let file = self.folder.join(format!("group-{}.jpg", self.people.links));
                let path = jpeg.filter(|jpeg| std::fs::write(&file, jpeg).is_ok()).map(|_| file);
                self.later(80, Event::Avatar { id: chat, full: false, path, changed: true });
            }
            Command::PickGroupPicture(chat) => {
                let path = Some(self.folder.join("lake.jpg"));
                self.later(80, Event::Avatar { id: chat, full: false, path, changed: true });
            }
            Command::PickNewGroupPicture => {
                let path = self.folder.join("lake.jpg");
                self.later(80, Event::NewGroupPicture(Ok(path)));
            }
            Command::LeaveGroup { chat, .. } => {
                if chat.ends_with("@newsletter") {
                    self.later(60, Event::ChatRemoved { chat });
                } else {
                    self.change_chat(&chat, |chat| {
                        chat.left = true;
                        chat.participants.retain(|id| id != ME);
                    });
                }
            }
            Command::JoinCommunitySubgroup { community, subgroup } => {
                let name = self
                    .extra
                    .communities
                    .iter()
                    .flat_map(|known| &known.subgroups)
                    .find(|group| group.id == subgroup)
                    .map_or("Group", |group| group.name.as_str())
                    .to_owned();
                self.add(&subgroup, &name, |_| {}, |chat| {
                    chat.last_activity = util::now();
                    chat.participants = [GRACE, ME].map(str::to_owned).to_vec();
                    chat.parent_group_jid = Some(community.clone());
                });
                let chat = self.chats.last().expect("just added").clone();
                self.later(100, Event::ChatUpdated(Box::new(chat)));
                self.later(150, Event::SubgroupJoined { community, subgroup, error: None });
            }
            Command::JoinInvite(target) => {
                let id = "120363000000000099@g.us";
                self.add(id, "Board game nights", |_| {}, |chat| {
                    chat.last_activity = util::now();
                    chat.participants = [NOAH, ME].map(str::to_owned).to_vec();
                });
                let chat = self.chats.last().expect("just added").clone();
                self.later(100, Event::ChatUpdated(Box::new(chat)));
                self.later(150, Event::InviteJoined { target, result: Ok((id.into(), false)) });
            }

            Command::SetBlocked { chat, blocked } => {
                if blocked {
                    self.people.blocked.insert(chat);
                } else {
                    self.people.blocked.remove(&chat);
                }
                let mut state = engine::blocking::Blocklist::default();
                state.ids = Some(self.people.blocked.clone());
                self.later(100, Event::Blocklist { state, error: None });
            }
            Command::SaveContact { id, full_name, first_name, .. } => {
                let contact = Contact { id, full_name: Some(full_name), first_name, push_name: None, saved: true };
                self.later(80, Event::Contacts(vec![contact]));
            }
            Command::NewContact { request, phone, full_name, first_name, .. } => {
                let digits: String = phone.chars().filter(char::is_ascii_digit).collect();
                let id = format!("{digits}@s.whatsapp.net");
                if let Some(name) = full_name.clone() {
                    let contact =
                        Contact { id: id.clone(), full_name: Some(name), first_name, push_name: None, saved: true };
                    self.later(80, Event::Contacts(vec![contact]));
                }
                self.later(120, Event::ContactReady { request, id, name: full_name.or(Some(phone)) });
            }
            Command::SetProfile { name, about } => {
                let name = name.unwrap_or_else(|| "Robin Hale".into());
                self.later(80, Event::Me { id: ME.into(), lid: None, name: Some(name), about });
            }

            Command::MarkStatusViewed { id, .. } => {
                if let Some(status) = self.extra.statuses.iter_mut().find(|status| status.id == id) {
                    status.viewed = true;
                }
                self.statuses_changed();
            }

            Command::ExportChat { request, chat, include_media } => {
                let messages = self.messages.get(&chat).map_or(0, |messages| messages.len() as u64);
                let counts = engine::archive::chat_export::Counts { messages, files: u64::from(include_media), missing: 0 };
                self.later(100, Event::ChatExportProgress { request, counts });
                let path = self.folder.join(if include_media { "chat.zip" } else { "chat.txt" });
                self.later(900, Event::ChatExportFinished { request, result: Ok(Some((path, counts))) });
            }
            Command::CancelChatExport => {
                self.waiting.retain(|(_, event)| {
                    !matches!(event, Event::ChatExportProgress { .. } | Event::ChatExportFinished { .. })
                });
            }
            command => self.answer_sticker(command),
        }
    }
}
