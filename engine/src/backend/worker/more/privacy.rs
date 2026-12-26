//! "My contacts except…": who is left out of last seen, profile photo, about and groups.
//!
//! The library changes these lists but cannot read them, so that question is put here the way WhatsApp Web does.

use serde_json::json;
use whatsapp_rust::NodeBuilder;
use whatsapp_rust::request::IqError;
use whatsapp_rust::wacore::iq::node::IqParseError;
use whatsapp_rust::wacore::iq::privacy::{
    DisallowedListAction, DisallowedListUpdate, DisallowedListUserEntry, PRIVACY_NAMESPACE, PrivacyCategory,
};
use whatsapp_rust::wacore::iq::spec::IqSpec;
use whatsapp_rust::wacore::request::InfoQuery;
use whatsapp_rust::wacore_binary::{NodeContent, NodeRef, Server};

use super::*;

/// What a list without anybody is marked with.
const NO_MARK: &str = "none";
/// The list was changed elsewhere since it was read.
const CONFLICT: u16 = 409;

#[derive(Clone, Debug, Default, PartialEq)]
struct Except {
    /// Changes with the list, so that nobody overwrites the change of another device
    mark: String,
    /// The hidden id of everybody in it, and the phone number if it is known
    people: Vec<(Jid, Option<Jid>)>,
}

struct AskExcept(PrivacyCategory);

impl IqSpec for AskExcept {
    type Response = Except;
    type Error = IqParseError;

    fn build_iq(&self) -> InfoQuery<'static> {
        let list = NodeBuilder::new("list").attr("name", self.0.as_str().to_owned()).attr("value", "contact_blacklist");
        let privacy = NodeBuilder::new("privacy").attr("addressing_mode", "lid").children([list.build()]);
        InfoQuery::get(PRIVACY_NAMESPACE, Jid::new("", Server::Pn), Some(NodeContent::Nodes(vec![privacy.build()])))
    }

    fn parse_response(&self, response: &NodeRef<'_>) -> Result<Except, IqParseError> {
        let missing = || IqParseError::MissingChild { tag: "privacy".to_owned() };
        let privacy = response.get_optional_child("privacy").ok_or_else(missing)?;
        let Some(list) = privacy.get_optional_child("list") else {
            return Ok(Except { mark: NO_MARK.into(), people: Vec::new() });
        };
        let jid = |node: &NodeRef<'_>, name: &str| node.get_attr(name).and_then(|jid| jid.to_string().parse::<Jid>().ok());
        let people = list.get_children_by_tag("user").filter_map(|user| Some((jid(user, "jid")?, jid(user, "pn_jid"))));
        let mark = list.get_attr("dhash").map_or_else(|| NO_MARK.to_owned(), |mark| mark.to_string());
        Ok(Except { mark, people: people.collect() })
    }
}

/// What has to change so that exactly the wanted people are in the list.
fn changes(known: &Except, wanted: &[(Jid, Option<Jid>)]) -> Vec<DisallowedListUserEntry> {
    let entry = |action, (jid, pn_jid): &(Jid, Option<Jid>)| DisallowedListUserEntry {
        action,
        jid: jid.clone(),
        pn_jid: pn_jid.clone(),
    };
    let holds = |list: &[(Jid, Option<Jid>)], jid: &Jid| list.iter().any(|(known, _)| known.user_base() == jid.user_base());
    let added = wanted.iter().filter(|(jid, _)| !holds(&known.people, jid));
    let gone = known.people.iter().filter(|(jid, _)| !holds(wanted, jid));
    added
        .map(|person| entry(DisallowedListAction::Add, person))
        .chain(gone.map(|person| entry(DisallowedListAction::Remove, person)))
        .collect()
}

fn category(kind: &str) -> Option<PrivacyCategory> {
    let kind = PrivacyKind::ALL.into_iter().find(|known| known.wire_name() == kind)?;
    kind.has_exceptions().then(|| kind.to_wire())
}

impl Worker {
    pub(super) fn load_except(&mut self, kind: String) {
        let (Some(client), Some(category)) = (self.connected_client(), category(&kind)) else {
            return self.voice().offline();
        };
        let voice = self.voice();
        let numbers = self.lid_to_pn.clone();
        self.in_background("Could not load the list", async move {
            let known = client.execute(AskExcept(category)).await?;
            let people: Vec<_> = known
                .people
                .iter()
                .map(|(jid, number)| new_group::canonical_jid(number.as_ref().unwrap_or(jid), &numbers))
                .collect();
            voice.tell(Tell::Event("privacy_except", json!({"kind": kind, "people": people})));
            Ok::<_, IqError>(())
        });
    }

    pub(super) fn save_except(&mut self, kind: String, people: Vec<ChatId>) {
        let (Some(client), Some(category)) = (self.connected_client(), category(&kind)) else {
            return self.voice().offline();
        };
        let voice = self.voice();
        let commands = self.commands.clone();
        self.in_background("Could not change who is left out", async move {
            let mut wanted = Vec::new();
            for id in &people {
                let Some(jid) = Self::jid_of(id) else { continue };
                let entry = client.get_lid_pn_entry(&jid).await.map_err(|error| error.to_string())?;
                match entry {
                    Some(entry) => wanted.push((Jid::lid(&*entry.lid), Some(Jid::pn(&*entry.phone_number)))),
                    None if jid.is_lid() => wanted.push((jid, None)),
                    // Without the hidden id WhatsApp does not know who is meant
                    None => return Err("WhatsApp has not told the id of one of these contacts yet".to_owned()),
                }
            }
            let mut last = String::new();
            // Another device may change the list at the same moment
            for _ in 0..2 {
                let known = client.execute(AskExcept(category.clone())).await.map_err(|error| error.to_string())?;
                let update = DisallowedListUpdate { dhash: known.mark.clone(), users: changes(&known, &wanted) };
                match client.set_privacy_disallowed_list(category.clone(), update).await {
                    Ok(_) => {
                        let _ = commands.send(Command::FetchAccountPrivacy);
                        voice.tell(Tell::Event("privacy_except", json!({"kind": kind, "people": people})));
                        return Ok(());
                    }
                    Err(IqError::ServerError { code: CONFLICT, .. }) => last = "The list was changed on another device".into(),
                    Err(error) => return Err(error.to_string()),
                }
            }
            Err(last)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(user: &str) -> (Jid, Option<Jid>) {
        (Jid::lid(user), Some(Jid::pn(format!("49{user}"))))
    }

    #[test]
    fn the_question_and_the_answer_look_like_on_whatsapp_web() {
        let question = AskExcept(PrivacyCategory::Last).build_iq();
        let Some(NodeContent::Nodes(nodes)) = question.content else { panic!("nothing asked") };
        assert_eq!(nodes[0].tag, "privacy");
        let asked = format!("{:?}", nodes[0]);
        for part in ["addressing_mode", "lid", "list", "last", "contact_blacklist"] {
            assert!(asked.contains(part), "{part} is missing in {asked}");
        }

        let user = |name: &str| {
            NodeBuilder::new("user").attr("jid", format!("{name}@lid")).attr("pn_jid", format!("49{name}@s.whatsapp.net")).build()
        };
        let list = NodeBuilder::new("list").attr("name", "last").attr("dhash", "abc").children([user("1"), user("2")]).build();
        let answer = NodeBuilder::new("iq").children([NodeBuilder::new("privacy").children([list]).build()]).build();
        let read = AskExcept(PrivacyCategory::Last).parse_response(&answer.as_node_ref()).unwrap();
        assert_eq!(read, Except { mark: "abc".into(), people: vec![person("1"), person("2")] });

        let empty = NodeBuilder::new("iq").children([NodeBuilder::new("privacy").build()]).build();
        let read = AskExcept(PrivacyCategory::Last).parse_response(&empty.as_node_ref()).unwrap();
        assert_eq!(read.mark, "none");
        assert!(read.people.is_empty());
    }

    #[test]
    fn only_the_difference_is_sent() {
        let known = Except { mark: "abc".into(), people: vec![person("1"), person("2")] };
        let sent = changes(&known, &[person("2"), person("3")]);
        let sent: Vec<_> = sent.iter().map(|entry| (entry.action, entry.jid.user_base().to_string())).collect();
        assert_eq!(sent, [(DisallowedListAction::Add, "3".into()), (DisallowedListAction::Remove, "1".into())]);
        assert!(changes(&known, &[person("1"), person("2")]).is_empty());
    }

    #[test]
    fn only_four_settings_have_such_a_list() {
        assert!(["last", "profile", "status", "groupadd"].into_iter().all(|kind| category(kind).is_some()));
        assert!(["online", "readreceipts", "calladd", "else"].into_iter().all(|kind| category(kind).is_none()));
    }
}
