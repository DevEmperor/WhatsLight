//! Channels: finding and following them, reacting, older posts, and running one of our own.

use serde_json::{Value, json};
use whatsapp_rust::{NewsletterMessage, NewsletterMetadata};

use super::*;
use crate::archive::ChannelPost;
use crate::more::Post;

const POSTS: u32 = 50;

fn described(channel: &NewsletterMetadata) -> Value {
    use whatsapp_rust::{NewsletterRole, NewsletterVerification};
    let role = match channel.role {
        Some(NewsletterRole::Owner) => "owner",
        Some(NewsletterRole::Admin) => "admin",
        Some(NewsletterRole::Subscriber) => "follower",
        _ => "",
    };
    json!({
        "id": channel.jid.to_string(),
        "name": channel.name,
        "text": channel.description,
        "followers": channel.subscriber_count,
        "verified": channel.verification == NewsletterVerification::Verified,
        "role": role,
        "link": channel.invite_code.as_ref().map(|code| format!("https://whatsapp.com/channel/{code}")),
        "created": channel.creation_time,
    })
}

fn post_of(message: &NewsletterMessage) -> Option<Post> {
    Some(Post {
        id: message.message_id.as_ref()?.to_string(),
        server: message.server_id,
        at: message.original_timestamp.unwrap_or(message.timestamp) as i64,
        mine: message.is_sender,
        raw: message.message.as_ref().map(|message| message.encode_to_vec()).unwrap_or_default(),
        reactions: message.reactions.iter().map(|reaction| (reaction.code.clone(), reaction.count)).collect(),
        views: message.views_count,
    })
}

/// The code at the end of a channel's link.
fn invite_code(link: &str) -> Option<&str> {
    let code = link.trim().split_once("whatsapp.com/channel/").map_or(link.trim(), |(_, code)| code);
    let code = code.split(['/', '?', '#']).next().unwrap_or_default();
    (!code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric())).then_some(code)
}

impl Worker {
    pub(super) fn find_channel(&mut self, link: &str) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let Some(code) = invite_code(link).map(str::to_owned) else {
            return self.sorry("Could not open the channel", "This is not a link of a channel");
        };
        let voice = self.voice();
        self.in_background("Could not open the channel", async move {
            let channel = client.newsletter().get_metadata_by_invite(&code).await?;
            voice.tell(Tell::Event("channel_found", described(&channel)));
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn load_channel(&mut self, chat: &str) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        self.in_background("Could not load the channel", async move {
            let channel = client.newsletter().get_metadata(&jid).await?;
            voice.tell(Tell::Event("channel", described(&channel)));
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn follow_channel(&mut self, id: &str) {
        let Some((client, jid)) = self.line_to(id) else { return };
        let voice = self.voice();
        self.in_background("Could not follow the channel", async move {
            let channel = client.newsletter().join(&jid).await?;
            voice.ask(Ask::ChannelFollowed { chat: channel.jid.to_string(), name: channel.name });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn channel_followed(&mut self, chat: ChatId, name: &str) {
        self.ensure_chat(&chat, Some(name));
        let _ = self.archive.rename_chat(&chat, name);
        let _ = self.archive.set_left(&chat, false);
        self.emit_chat(&chat);
        self.load_channel_posts(chat.clone(), false);
        self.tell(Tell::Open(chat));
    }

    /// Reads the newest posts, or those before the oldest we have.
    pub(super) fn load_channel_posts(&mut self, chat: ChatId, older: bool) {
        let Some((client, jid)) = self.connected_client().zip(Self::jid_of(&chat)) else { return };
        let before = if older {
            match self.archive.oldest_channel_post(&chat).ok().flatten() {
                Some(before) => Some(before),
                None => return self.channel_posts(chat, Vec::new(), true),
            }
        } else {
            None
        };
        let voice = self.voice();
        tokio::spawn(async move {
            let channel = client.newsletter();
            let posts = match channel.get_messages(jid.clone(), POSTS, before).await {
                Ok(posts) => posts.iter().filter_map(post_of).collect(),
                Err(error) => {
                    log::warn!("posts of a channel not read: {error}");
                    if older {
                        // The window waits for an answer
                        voice.ask(Ask::ChannelPosts { chat, posts: Vec::new(), older });
                    }
                    return;
                }
            };
            voice.ask(Ask::ChannelPosts { chat, posts, older });
            if !older && let Err(error) = channel.subscribe_live_updates(jid).await {
                log::debug!("no live numbers of a channel: {error}");
            }
        });
    }

    pub(super) fn channel_posts(&mut self, chat: ChatId, posts: Vec<Post>, older: bool) {
        if self.archive.chat(&chat).ok().flatten().is_none() {
            return;
        }
        let oldest = self.archive.messages(&chat, None, usize::MAX >> 1).unwrap_or_default().into_iter().next();
        let mut added = false;
        for post in posts {
            let counted = ChannelPost {
                server: post.server,
                views: post.views,
                reactions: post.reactions,
                mine: String::new(),
            };
            let known = self.archive.message(&chat, &post.id).ok().flatten();
            if known.is_none() {
                let Some(content) =
                    wa::Message::decode_from_slice(&post.raw).ok().as_ref().and_then(|message| classify(message))
                else {
                    continue;
                };
                let row = Message {
                    id: post.id.clone(),
                    chat: chat.clone(),
                    sender: chat.clone(),
                    sender_name: None,
                    from_me: post.mine,
                    timestamp: post.at,
                    history_order: None,
                    content,
                    status: if post.mine { Delivery::Sent } else { Delivery::None },
                    delivered_at: None,
                    read_at: None,
                    quoted: None,
                    reactions: Vec::new(),
                    edited: false,
                    mentions: Vec::new(),
                    forwarded: false,
                    thumbnail: None,
                };
                if let Err(error) = self.archive.insert_message(&row, Some(&post.raw)) {
                    log::warn!("could not store a post of a channel: {error}");
                    continue;
                }
                added = true;
            }
            let _ = self.archive.put_channel_post(&chat, &post.id, &counted);
            if known.is_some() {
                self.emit_message(&chat, &post.id);
            }
        }
        if older {
            // The window waits for an answer even if there is nothing older
            self.load_chat(chat, oldest.map(|row| (row.timestamp, row.id)));
        } else if added {
            self.load_chat(chat.clone(), None);
            self.emit_chat(&chat);
        }
    }

    pub(super) fn channel_react(&mut self, chat: ChatId, id: String, emoji: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let Some(post) = self.archive.channel_post(&chat, &id).ok().flatten() else {
            return self.sorry("Could not react", "This post is not known yet");
        };
        let voice = self.voice();
        self.in_background("Could not react", async move {
            client.newsletter().send_reaction_raw(&jid, post.server, &emoji).await?;
            voice.ask(Ask::ChannelReacted { chat, id, emoji });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    /// Counts our own reaction at once instead of waiting for the channel's next numbers.
    pub(super) fn channel_reacted(&mut self, chat: &str, id: &str, emoji: &str) {
        let Some(mut post) = self.archive.channel_post(chat, id).ok().flatten() else { return };
        let before = std::mem::replace(&mut post.mine, emoji.to_owned());
        if !before.is_empty()
            && let Some(reaction) = post.reactions.iter_mut().find(|(code, _)| *code == before)
        {
            reaction.1 = reaction.1.saturating_sub(1);
        }
        if !emoji.is_empty() {
            match post.reactions.iter_mut().find(|(code, _)| code == emoji) {
                Some(reaction) => reaction.1 += 1,
                None => post.reactions.push((emoji.to_owned(), 1)),
            }
        }
        post.reactions.retain(|(_, count)| *count > 0);
        let _ = self.archive.put_channel_post(chat, id, &post);
        let _ = self.archive.react_channel_post(chat, id, emoji);
        self.emit_message(chat, id);
    }

    pub(super) fn channel_event(&mut self, event: &wa_events::Event) {
        let wa_events::Event::NewsletterLiveUpdate(update) = event else { return };
        let chat = update.newsletter_jid.to_string();
        for message in &update.messages {
            let Some(id) = self.archive.channel_post_id(&chat, message.server_id).ok().flatten() else { continue };
            let post = ChannelPost {
                server: message.server_id,
                views: None,
                reactions: message.reactions.iter().map(|reaction| (reaction.code.clone(), reaction.count)).collect(),
                mine: String::new(),
            };
            let _ = self.archive.put_channel_post(&chat, &id, &post);
            self.emit_message(&chat, &id);
        }
    }

    pub(super) fn create_channel(&mut self, name: String, text: String) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        self.in_background("Could not create the channel", async move {
            let text = Some(text.trim()).filter(|text| !text.is_empty());
            let channel = client.newsletter().create(name.trim(), text).await?;
            voice.ask(Ask::ChannelFollowed { chat: channel.jid.to_string(), name: channel.name });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn edit_channel(&mut self, chat: &str, name: String, text: String) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        self.in_background("Could not change the channel", async move {
            let channel = client.newsletter().update(&jid, Some(name.trim()), Some(text.trim())).await?;
            voice.ask(Ask::ChannelRenamed { chat: jid.to_string(), name: channel.name.clone() });
            voice.tell(Tell::Event("channel", described(&channel)));
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn channel_renamed(&mut self, chat: &str, name: &str) {
        if !name.trim().is_empty() {
            let _ = self.archive.rename_chat(chat, name);
            self.emit_chat(chat);
        }
    }

    pub(super) fn delete_channel(&mut self, chat: ChatId) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        self.in_background("Could not delete the channel", async move {
            client.newsletter().delete(&jid).await?;
            voice.ask(Ask::ChannelDeleted { chat });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn channel_deleted(&mut self, chat: &str) {
        self.finish_leave(chat, true);
        self.voice().done("Channel deleted");
    }

    pub(super) fn post_to_channel(&mut self, chat: ChatId, text: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        self.in_background("Could not post to the channel", async move {
            client.send_message(jid, wa::Message::text(&text)).await?;
            voice.ask(Ask::LoadChannelPosts { chat, older: false });
            Ok::<_, whatsapp_rust::SendError>(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::invite_code;

    #[test]
    fn a_channel_link_ends_with_its_code() {
        assert_eq!(invite_code("https://whatsapp.com/channel/0029VaExample"), Some("0029VaExample"));
        assert_eq!(invite_code("https://www.whatsapp.com/channel/0029VaExample/175?x=1"), Some("0029VaExample"));
        assert_eq!(invite_code("0029VaExample"), Some("0029VaExample"));
        assert_eq!(invite_code("https://example.com/channel"), None);
        assert_eq!(invite_code(""), None);
    }
}
