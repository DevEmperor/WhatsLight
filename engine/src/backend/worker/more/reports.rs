//! Reports about the account and its channels, which WhatsApp makes on request within a few days.
//!
//! The library does not know them, so the question is put here the way WhatsApp Web does.

use serde_json::{Value, json};
use whatsapp_rust::NodeBuilder;
use whatsapp_rust::request::IqError;
use whatsapp_rust::wacore::iq::node::IqParseError;
use whatsapp_rust::wacore::iq::spec::IqSpec;
use whatsapp_rust::wacore::request::InfoQuery;
use whatsapp_rust::wacore_binary::{NodeContent, NodeRef, Server};

use super::*;

/// What WhatsApp answers to a question about a report nobody requested
const NOT_FOUND: u16 = 404;
/// Larger than any report should be
const MOST: u64 = 2 * 1024 * 1024 * 1024;

struct AskReport {
    /// About the channels, otherwise about the account
    channels: bool,
    action: &'static str,
}

#[derive(Debug, PartialEq)]
enum Report {
    None,
    /// It is ready at this time
    Pending(i64),
    Ready { until: i64, file: Box<wa::message::DocumentMessage> },
}

impl IqSpec for AskReport {
    type Response = Report;
    type Error = IqParseError;

    fn build_iq(&self) -> InfoQuery<'static> {
        let mut report = NodeBuilder::new("gdpr").attr("action", self.action);
        if self.channels {
            report = report.attr("report_type", "newsletters");
        }
        let content = NodeContent::Nodes(vec![report.build()]);
        InfoQuery::get("urn:xmpp:whatsapp:account", Jid::new("", Server::Pn), Some(content))
    }

    fn parse_response(&self, response: &NodeRef<'_>) -> Result<Report, IqParseError> {
        let time = |node: &NodeRef<'_>, name: &str| node.get_attr(name).and_then(|at| at.to_string().parse().ok()).unwrap_or(0);
        let Some(report) = response.get_optional_child("gdpr") else { return Ok(Report::None) };
        let Some(document) = report.get_optional_child("document") else { return Ok(Report::Pending(time(report, "timestamp"))) };
        let missing = || IqParseError::MissingChild { tag: "document".to_owned() };
        let message = wa::Message::decode_from_slice(document.content_bytes().ok_or_else(missing)?).map_err(|_| missing())?;
        let file = message.document_message.as_option().cloned().ok_or_else(missing)?;
        Ok(Report::Ready { until: time(document, "expiration"), file: Box::new(file) })
    }
}

impl AskReport {
    /// WhatsApp answers with an error if there is no report, which is no failure unless one was just requested.
    async fn ask(self, client: &Client) -> Result<Report, IqError> {
        let action = self.action;
        match client.execute(self).await {
            Err(error) if action != "request" && is_missing(&error) => Ok(Report::None),
            answer => answer,
        }
    }
}

fn is_missing(error: &IqError) -> bool {
    matches!(error, IqError::ServerError { code: NOT_FOUND, .. })
}

fn shown(kind: &str, report: &Report) -> Value {
    match report {
        Report::None => json!({"kind": kind, "state": "none"}),
        Report::Pending(at) => json!({"kind": kind, "state": "pending", "at": at}),
        Report::Ready { until, file } => json!({"kind": kind, "state": "ready", "at": until, "size": file.file_length}),
    }
}

impl Worker {
    /// `action` is "status", "request" or "delete". WhatsApp makes only one report at a time.
    pub(super) fn account_report(&mut self, kind: String, action: &str) {
        let voice = self.voice();
        let channels = kind == "channels";
        let (what, action) = match action {
            "request" => ("Could not request the report", "request"),
            "delete" => ("Could not delete the report", "delete"),
            _ => {
                // Nobody asked for the status, the page simply shows it
                let Some(client) = self.connected_client() else { return };
                tokio::spawn(async move {
                    match (AskReport { channels, action: "status" }).ask(&client).await {
                        Ok(report) => voice.tell(Tell::Event("report", shown(&kind, &report))),
                        Err(error) => log::warn!("no word about the report: {error}"),
                    }
                });
                return;
            }
        };
        let Some(client) = self.connected_client() else { return voice.offline() };
        self.in_background(what, async move {
            if action == "request" {
                let other = AskReport { channels: !channels, action: "status" }.ask(&client).await?;
                if other != Report::None {
                    AskReport { channels: !channels, action: "delete" }.ask(&client).await?;
                    let other = if channels { "account" } else { "channels" };
                    voice.tell(Tell::Event("report", shown(other, &Report::None)));
                }
            }
            AskReport { channels, action }.ask(&client).await?;
            let report = AskReport { channels, action: "status" }.ask(&client).await?;
            voice.tell(Tell::Event("report", shown(&kind, &report)));
            Ok::<_, IqError>(())
        });
    }

    /// Puts the finished report into the folder for saved files.
    pub(super) fn save_report(&mut self, kind: &str) {
        let Some(client) = self.connected_client() else { return self.voice().offline() };
        let voice = self.voice();
        let channels = kind == "channels";
        let folder = self.download_folder.clone().or_else(|| save_dialog_dir(None));
        self.in_background("Could not download the report", async move {
            let folder = folder.ok_or("There is no folder for downloads")?;
            let report = AskReport { channels, action: "status" }.ask(&client).await.map_err(|error| error.to_string())?;
            let Report::Ready { file, .. } = report else { return Err("It is not available any more".to_owned()) };
            let path = folder.join(if channels { "My channels activity.zip" } else { "My account info.zip" });
            let path = fetch_attachment(&client, &*file, &folder, &path, MOST, true, None, None).await?;
            voice.tell(Tell::Event("report_saved", json!({"path": path})));
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(children: Vec<whatsapp_rust::wacore_binary::Node>) -> Report {
        let node = NodeBuilder::new("iq").children(children).build();
        AskReport { channels: false, action: "status" }.parse_response(&node.as_node_ref()).unwrap()
    }

    #[test]
    fn a_report_is_asked_for_ready_or_neither() {
        assert_eq!(answer(vec![]), Report::None);
        let waiting = NodeBuilder::new("gdpr").attr("timestamp", "1700000000").build();
        assert_eq!(answer(vec![waiting]), Report::Pending(1_700_000_000));
        let mut file = wa::message::DocumentMessage::default();
        file.file_length = Some(5000);
        let mut message = wa::Message::default();
        message.document_message = MessageField::some(file.clone());
        let document = NodeBuilder::new("document").attr("creation", "1").attr("expiration", "9").bytes(message.encode_to_vec()).build();
        let ready = answer(vec![NodeBuilder::new("gdpr").children([document]).build()]);
        assert_eq!(ready, Report::Ready { until: 9, file: Box::new(file) });
        assert_eq!(shown("account", &ready), json!({"kind": "account", "state": "ready", "at": 9, "size": 5000}));
    }

    #[test]
    fn only_the_report_on_channels_names_its_kind() {
        let kind = |channels| {
            let query = AskReport { channels, action: "request" }.build_iq();
            let Some(NodeContent::Nodes(nodes)) = query.content else { panic!("no question") };
            nodes[0].attrs().optional_string("report_type").map(|kind| kind.to_string())
        };
        assert_eq!(kind(false), None);
        assert_eq!(kind(true).as_deref(), Some("newsletters"));
    }
}
