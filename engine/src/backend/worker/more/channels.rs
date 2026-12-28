//! Channels: finding and following them, reacting, older posts, and running one of our own.

use serde_json::{Value, json};
use whatsapp_rust::{NewsletterMessage, NewsletterMetadata};

use super::*;
use crate::archive::ChannelPost;
use crate::more::Post;

const POSTS: u32 = 50;

/// As many as WhatsApp Web shows at most
const FOLLOWERS: u32 = 500;

const DIRECTORY_PAGE: u32 = 50;

/// The insights of a channel cover this many days
const INSIGHT_DAYS: u32 = 30;

fn role_name(role: Option<&whatsapp_rust::NewsletterRole>) -> &'static str {
    use whatsapp_rust::NewsletterRole as Role;
    match role {
        Some(Role::Owner) => "owner",
        Some(Role::Admin) => "admin",
        Some(Role::Subscriber) => "follower",
        _ => "",
    }
}

fn follower(person: &whatsapp_rust::NewsletterFollower) -> Value {
    json!({
        "id": person.phone_jid.as_ref().unwrap_or(&person.jid).to_non_ad_string(),
        "name": person.display_name,
        "role": role_name(person.role.as_ref()),
        "since": person.follow_time,
    })
}

fn described(channel: &NewsletterMetadata) -> Value {
    use whatsapp_rust::NewsletterVerification;
    let role = role_name(channel.role.as_ref());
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

/// A page of the directory. WhatsApp sends numbers as words now and then, so nothing is taken for granted.
fn directory(answer: &Value, page: &str) -> (Vec<Value>, Option<String>) {
    let number = |value: &Value| value.as_u64().or_else(|| value.as_str()?.parse().ok());
    let found = answer[page]["result"].as_array().map(Vec::as_slice).unwrap_or_default();
    let channels = found
        .iter()
        .filter_map(|channel| {
            let about = &channel["thread_metadata"];
            let id = channel["id"].as_str().filter(|id| id.ends_with("@newsletter"))?;
            Some(json!({
                "id": id,
                "name": about["name"]["text"].as_str().filter(|name| !name.is_empty())?,
                "text": about["description"]["text"],
                "followers": number(&about["subscribers_count"]).unwrap_or_default(),
                "verified": about["verification"] == "VERIFIED",
                "link": about["invite"].as_str().map(|code| format!("https://whatsapp.com/channel/{code}")),
            }))
        })
        .collect();
    let end = &answer[page]["page_info"];
    let more = end["hasNextPage"] == true || end["hasNextPage"] == "true";
    let next = end["endCursor"].as_str().filter(|_| more).filter(|cursor| !cursor.is_empty());
    (channels, next.map(str::to_owned))
}

/// Where the pictures of that page are, so that nobody has to ask for every channel on its own
fn directory_pictures(answer: &Value, page: &str) -> Vec<(ChatId, crate::backend::ChannelPicture)> {
    let place = |picture: &Value| picture["direct_path"].as_str().filter(|path| !path.is_empty()).map(str::to_owned);
    let found = answer[page]["result"].as_array().map(Vec::as_slice).unwrap_or_default();
    found
        .iter()
        .filter_map(|channel| {
            let about = &channel["thread_metadata"];
            let picture = crate::backend::ChannelPicture { full: place(&about["picture"]), preview: place(&about["preview"]) };
            let known = picture.full.is_some() || picture.preview.is_some();
            Some((channel["id"].as_str().filter(|id| known && id.ends_with("@newsletter"))?.into(), picture))
        })
        .collect()
}

/// What WhatsApp Web asks the directory for
fn directory_question(look: &Value, region: Option<String>) -> Value {
    let categories: Vec<&str> = look["category"].as_str().filter(|category| !category.is_empty()).into_iter().collect();
    let mut input = json!({ "limit": DIRECTORY_PAGE, "start_cursor": look["after"] });
    if look["text"] == "" {
        input["view"] = look["view"].clone();
        input["filters"] = json!({ "country_codes": region.into_iter().collect::<Vec<_>>(), "categories": categories });
    } else {
        input["search_text"] = look["text"].clone();
        input["categories"] = json!(categories);
    }
    json!({ "input": input, "fetch_status_metadata": false })
}

fn insight_question(chat: &str) -> Value {
    let days = json!({ "number_of_days": INSIGHT_DAYS });
    let day = json!({ "number_of_days": 1 });
    let country = json!({ "number_of_days": INSIGHT_DAYS, "country": true });
    // The numbers are those WhatsApp Web gives them, the answer names them again
    json!({ "input": { "newsletter_id": chat, "metrics": [
        { "id": 1, "type": "UNIQUE_VISITORS", "group_by": days },
        { "id": 3, "type": "NET_FOLLOWS", "group_by": days },
        { "id": 5, "type": "UNIQUE_VISITORS", "group_by": country, "limit": 10 },
        { "id": 8, "type": "FOLLOWS", "group_by": day, "limit": INSIGHT_DAYS },
        { "id": 9, "type": "UNFOLLOWS", "group_by": day, "limit": INSIGHT_DAYS },
    ] } })
}

/// {reached, net, days: [[time, new, gone]], countries: [[code, reached]]}, or nothing as long as WhatsApp has none
fn insights(answer: &Value) -> Value {
    let number = |value: &Value| value.as_i64().or_else(|| value.as_str()?.parse().ok());
    let all = &answer["xwa2_newsletter_admin_insights"];
    let values = |id: i64| -> &[Value] {
        let of = all["result"].as_array().and_then(|all| all.iter().find(|metric| number(&metric["id"]) == Some(id)));
        of.and_then(|metric| metric["values"].as_array()).map(Vec::as_slice).unwrap_or_default()
    };
    let total = |id| values(id).first().and_then(|value| number(&value["value"]));
    if all["metrics_status"] != "OK" || total(1).is_none() {
        return Value::Null;
    }
    let mut days = std::collections::BTreeMap::<i64, (i64, i64)>::new();
    for (id, gone) in [(8, false), (9, true)] {
        for value in values(id) {
            let (Some(at), Some(count)) = (number(&value["timestamp"]), number(&value["value"])) else { continue };
            let day = days.entry(at).or_default();
            *if gone { &mut day.1 } else { &mut day.0 } = count;
        }
    }
    let mut countries: Vec<(String, i64)> = values(5)
        .iter()
        .filter_map(|value| Some((value["country"].as_str()?.to_uppercase(), number(&value["value"])?)))
        // WhatsApp Web leaves out countries with so few people that they could be known
        .filter(|(_, count)| *count >= 10)
        .collect();
    countries.sort_by_key(|(_, count)| -count);
    json!({
        "reached": total(1), "net": total(3), "countries": countries,
        "days": days.into_iter().map(|(at, (new, gone))| (at, new, gone)).collect::<Vec<_>>(),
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
        votes: message.votes.iter().map(|vote| (hexed(vote.option_hash.as_slice()), vote.count)).collect(),
    })
}

pub(super) fn hexed(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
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

    /// `look` has the words, view, category and place that were asked for. The answer repeats them, because
    /// somebody may have typed on meanwhile.
    pub(super) fn browse_channels(&mut self, mut look: Value) {
        use whatsapp_rust::wacore::iq::mex_operations as known;
        let voice = self.voice();
        let Some(client) = self.connected_client() else {
            look["failed"] = json!(true);
            return self.tell(Tell::Event("channels_found", look));
        };
        let me = self.me();
        let region = crate::model::phone_of(&me).and_then(crate::util::home_region).map(|region| region.as_ref().to_owned());
        let question = directory_question(&look, region);
        tokio::spawn(async move {
            let searched = look["text"] != "";
            let answer = if searched {
                let search = whatsapp_rust::mex_operation!(known::fetch_newsletter_directory_search_results);
                client.mex().execute(search.raw_request(question)).await
            } else {
                let list = whatsapp_rust::mex_operation!(known::fetch_newsletter_directory_list);
                client.mex().execute(list.raw_request(question)).await
            };
            match answer.map(|answer| answer.data) {
                Ok(Some(data)) => {
                    let page = if searched { "xwa2_newsletters_directory_search" } else { "xwa2_newsletters_directory_list" };
                    let (channels, next) = directory(&data, page);
                    let pictures = directory_pictures(&data, page);
                    log::info!("channel directory: {} channels, {} with a picture", channels.len(), pictures.len());
                    let _ = voice.commands.send(Command::ChannelPictures(Some(pictures)));
                    look["channels"] = json!(channels);
                    look["next"] = json!(next);
                }
                Ok(None) => look["failed"] = json!(true),
                Err(error) => {
                    log::warn!("the channel directory did not answer: {error}");
                    look["failed"] = json!(true);
                }
            }
            voice.tell(Tell::Event("channels_found", look));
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

    /// WhatsApp only tells the people who run a channel.
    pub(super) fn load_followers(&mut self, chat: &str) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        let chat = chat.to_owned();
        self.in_background("Could not load the followers", async move {
            let followers = client.newsletter().get_followers(&jid, FOLLOWERS).await?;
            let people: Vec<Value> = followers.iter().map(follower).collect();
            voice.tell(Tell::Event("followers", json!({ "id": chat, "people": people })));
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn load_insights(&mut self, chat: &str) {
        let Some((client, _)) = self.line_to(chat) else { return };
        let voice = self.voice();
        let chat = chat.to_owned();
        tokio::spawn(async move {
            let ask = whatsapp_rust::mex_operation!(whatsapp_rust::wacore::iq::mex_operations::fetch_newsletter_insights);
            match client.mex().execute(ask.raw_request(insight_question(&chat))).await {
                Ok(answer) => {
                    let insights = insights(&answer.data.unwrap_or_default());
                    voice.tell(Tell::Event("insights", json!({ "id": chat, "insights": insights })));
                }
                // The page simply goes without them
                Err(error) => log::warn!("no insights of the channel: {error}"),
            }
        });
    }

    pub(super) fn invite_channel_admins(&mut self, chat: &str, name: &str, people: &[ChatId], text: &str) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        for person in people {
            let Some(target) = Self::jid_of(person) else { continue };
            let (client, voice, jid) = (client.clone(), self.voice(), jid.clone());
            let (chat, name, person, text) = (chat.to_owned(), name.to_owned(), person.clone(), text.to_owned());
            self.in_background("Could not invite the admin", async move {
                // WhatsApp knows admins by their privacy id only
                let target = super::presence_target(&client, target).await;
                let ask = whatsapp_rust::mex_operation!(whatsapp_rust::wacore::iq::mex_operations::create_newsletter_admin_invite);
                let who = json!({ "newsletter_id": jid.to_string(), "user_id": target.to_string() });
                let answer = client.mex().execute(ask.raw_request(who)).await?.data.unwrap_or_default();
                let until = &answer["xwa2_newsletter_admin_invite_create"]["invite_expiration_time"];
                let expires = until.as_i64().or_else(|| until.as_str()?.parse().ok()).unwrap_or_default();
                voice.ask(Ask::SendAdminInvite { chat, name, person, text, expires });
                Ok::<_, whatsapp_rust::MexError>(())
            });
        }
    }

    pub(super) fn send_admin_invite(&mut self, chat: ChatId, name: String, person: &str, text: String, expires: i64) {
        let mut invite = wa::message::NewsletterAdminInviteMessage::default();
        invite.newsletter_jid = Some(chat);
        invite.newsletter_name = Some(name);
        invite.caption = Some(text).filter(|text| !text.is_empty());
        invite.invite_expiration = Some(expires);
        let mut message = wa::Message::default();
        message.newsletter_admin_invite_message = MessageField::some(invite);
        self.ensure_chat(person, None);
        self.send_as_read(person, message);
    }

    pub(super) fn accept_channel_admin(&mut self, chat: &str) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let voice = self.voice();
        self.in_background("Could not accept the invitation", async move {
            let ask = whatsapp_rust::mex_operation!(whatsapp_rust::wacore::iq::mex_operations::accept_newsletter_admin_invite);
            client.mex().execute(ask.raw_request(json!({ "newsletter_id": jid.to_string() }))).await?;
            // An admin follows the channel too, and joining again does no harm
            voice.ask(Ask::FollowChannel { id: jid.to_string() });
            voice.ask(Ask::LoadChannel { chat: jid.to_string() });
            Ok::<_, whatsapp_rust::MexError>(())
        });
    }

    pub(super) fn dismiss_channel_admin(&mut self, chat: ChatId, person: &str) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let Some(person) = Self::jid_of(person) else { return };
        let voice = self.voice();
        self.in_background("Could not dismiss the admin", async move {
            client.newsletter().demote_admin(&jid, &person).await?;
            voice.ask(Ask::LoadFollowers { chat });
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
                votes: post.votes,
                ..ChannelPost::default()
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
                votes: message.votes.iter().map(|vote| (hexed(&vote.option_hash), vote.count)).collect(),
                ..ChannelPost::default()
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

    /// Votes in a poll of a channel. No answers take the vote back.
    pub(super) fn channel_vote(&mut self, chat: &str, id: &str, options: &[String]) {
        let Some((client, jid)) = self.line_to(chat) else { return };
        let Some(post) = self.archive.channel_post(chat, id).ok().flatten() else {
            return self.sorry("Could not vote", "This post is not known yet");
        };
        let hashes: Vec<whatsapp_rust::PollOptionHash> =
            options.iter().map(|option| whatsapp_rust::wacore::poll::compute_option_hash(option)).collect();
        // Counted at once, the channel's next numbers correct it
        let count = |votes: &mut Vec<(String, u64)>, options: &[String], up: bool| {
            for option in options {
                let hash = hexed(whatsapp_rust::wacore::poll::compute_option_hash(option).as_slice());
                match votes.iter_mut().find(|(known, _)| *known == hash) {
                    Some((_, count)) if up => *count += 1,
                    Some((_, count)) => *count = count.saturating_sub(1),
                    None if up => votes.push((hash, 1)),
                    None => {}
                }
            }
        };
        let mut counted = post.clone();
        count(&mut counted.votes, &post.vote, false);
        count(&mut counted.votes, options, true);
        let _ = self.archive.put_channel_post(chat, id, &counted);
        let _ = self.archive.vote_channel_post(chat, id, options);
        self.emit_message(chat, id);
        let voice = self.voice();
        let (chat, id) = (chat.to_owned(), id.to_owned());
        self.in_background("Could not vote", async move {
            let sent = client.newsletter().send_poll_vote_raw(&jid, post.server, &hashes).await;
            if sent.is_err() {
                voice.ask(Ask::VoteFailed { chat, id, votes: post.votes, vote: post.vote });
            }
            sent.map(|_| ())
        });
    }

    pub(super) fn vote_failed(&mut self, chat: &str, id: &str, votes: Vec<(String, u64)>, vote: &[String]) {
        let Some(mut post) = self.archive.channel_post(chat, id).ok().flatten() else { return };
        post.votes = votes;
        let _ = self.archive.put_channel_post(chat, id, &post);
        let _ = self.archive.vote_channel_post(chat, id, vote);
        self.emit_message(chat, id);
    }

    pub(super) fn edit_post(&mut self, chat: ChatId, id: String, text: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        self.in_background("Could not change the post", async move {
            client.newsletter().edit_message_raw(&jid, id.as_str(), wa::Message::text(&text)).await?;
            voice.ask(Ask::PostChanged { chat, id, text: Some(text) });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn delete_post(&mut self, chat: ChatId, id: String) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        self.in_background("Could not delete the post", async move {
            client.newsletter().revoke_message_raw(&jid, id.as_str()).await?;
            voice.ask(Ask::PostChanged { chat, id, text: None });
            Ok::<_, whatsapp_rust::NewsletterError>(())
        });
    }

    pub(super) fn post_changed(&mut self, chat: &str, id: &str, text: Option<String>) {
        let (content, edited) = match text {
            Some(text) => (Content::text(text), true),
            None => (Content::Revoked, false),
        };
        if let Err(error) = self.archive.set_content(chat, id, &content, edited) {
            log::warn!("could not store a changed post: {error}");
        }
        self.emit_message(chat, id);
        self.emit_chat(chat);
    }

    /// Changes the picture of a channel of ours, or takes it away.
    pub(super) fn channel_picture(&mut self, chat: ChatId, path: Option<PathBuf>) {
        let Some((client, jid)) = self.line_to(&chat) else { return };
        let voice = self.voice();
        self.in_background("Could not change the picture", async move {
            let channel = match path {
                Some(path) => {
                    let jpeg = tokio::task::spawn_blocking(move || profile_picture_jpeg(&path))
                        .await
                        .map_err(|error| error.to_string())??;
                    client.newsletter().set_picture(&jid, &jpeg).await
                }
                None => client.newsletter().remove_picture(&jid).await,
            };
            channel.map_err(|error| error.to_string())?;
            voice.done("The picture was changed");
            voice.ask(Ask::LoadChannel { chat });
            Ok::<_, String>(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{directory, directory_pictures, directory_question, insight_question, insights, invite_code};
    use serde_json::json;

    #[test]
    fn the_directory_is_asked_like_whatsapp_web_does() {
        assert_eq!(crate::util::home_region("447400123456").map(|region| region.as_ref().to_owned()).as_deref(), Some("GB"));
        let look = json!({ "text": "", "view": "TRENDING", "category": "NEWS", "after": null });
        let asked = directory_question(&look, Some("DE".into()));
        assert_eq!(asked["input"]["view"], "TRENDING");
        assert_eq!(asked["input"]["filters"], json!({ "country_codes": ["DE"], "categories": ["NEWS"] }));
        let look = json!({ "text": "weather", "view": "TRENDING", "category": "", "after": "abc" });
        let asked = directory_question(&look, Some("DE".into()));
        assert_eq!(asked["input"], json!({ "search_text": "weather", "categories": [], "limit": 50, "start_cursor": "abc" }));
    }

    #[test]
    fn insights_are_read_by_their_numbers() {
        let metric = |id: serde_json::Value, values: serde_json::Value| json!({ "id": id, "values": values });
        let answer = json!({ "xwa2_newsletter_admin_insights": { "metrics_status": "OK", "result": [
            metric(json!("1"), json!([{ "value": "1200" }])),
            metric(json!(3), json!([{ "value": -4 }])),
            metric(json!(5), json!([{ "country": "gb", "value": "40" }, { "country": "de", "value": "900" }, { "country": "fr", "value": 3 }])),
            metric(json!(8), json!([{ "timestamp": "200", "value": "5" }, { "timestamp": "100", "value": "2" }])),
            metric(json!(9), json!([{ "timestamp": "200", "value": "1" }])),
        ] } });
        assert_eq!(insights(&answer), json!({
            "reached": 1200, "net": -4, "countries": [["DE", 900], ["GB", 40]], "days": [[100, 2, 0], [200, 5, 1]],
        }));
        assert_eq!(insights(&json!({ "xwa2_newsletter_admin_insights": { "metrics_status": "MISSING" } })), json!(null));
        assert_eq!(insight_question("1@newsletter")["input"]["metrics"][0]["group_by"]["number_of_days"], 30);
    }

    #[test]
    fn a_page_of_the_directory_is_read() {
        let about = |name: &str, count: serde_json::Value| {
            json!({ "name": { "text": name }, "description": { "text": "News" }, "subscribers_count": count, "verification": "VERIFIED", "invite": "0029Va" })
        };
        let answer = json!({ "list": {
            "page_info": { "hasNextPage": "true", "endCursor": "next" },
            "result": [
                { "id": "1@newsletter", "thread_metadata": about("Mountain weather", json!("1200")) },
                { "id": "2@newsletter", "thread_metadata": about("", json!(5)) },
                { "id": "3@newsletter", "thread_metadata": about("City museum", json!(42)) },
                { "thread_metadata": {} },
            ],
        }});
        let (channels, next) = directory(&answer, "list");
        assert_eq!(channels.iter().map(|channel| channel["followers"].as_u64()).collect::<Vec<_>>(), [Some(1200), Some(42)]);
        assert_eq!((channels[0]["verified"].clone(), next.as_deref()), (json!(true), Some("next")));
        assert_eq!(directory(&json!({}), "list"), (Vec::new(), None));
        assert_eq!(directory_pictures(&answer, "list"), Vec::new());
        let answer = json!({ "list": { "result": [
            { "id": "1@newsletter", "thread_metadata": { "picture": { "direct_path": "/v/large.jpg" }, "preview": { "direct_path": "/v/small.jpg" } } },
            { "id": "2@newsletter", "thread_metadata": { "picture": null, "preview": { "direct_path": "" } } },
        ]}});
        let small = crate::backend::ChannelPicture { full: Some("/v/large.jpg".into()), preview: Some("/v/small.jpg".into()) };
        assert_eq!(directory_pictures(&answer, "list"), [("1@newsletter".into(), small)]);
    }

    #[test]
    fn a_channel_link_ends_with_its_code() {
        assert_eq!(invite_code("https://whatsapp.com/channel/0029VaExample"), Some("0029VaExample"));
        assert_eq!(invite_code("https://www.whatsapp.com/channel/0029VaExample/175?x=1"), Some("0029VaExample"));
        assert_eq!(invite_code("0029VaExample"), Some("0029VaExample"));
        assert_eq!(invite_code("https://example.com/channel"), None);
        assert_eq!(invite_code(""), None);
    }
}
