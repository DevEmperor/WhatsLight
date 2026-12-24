//! The few definitions the engine needs from the interface.

/// Chat and message a clicked notification opens. A call has no message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationTarget {
    pub account: crate::model::AccountId,
    pub chat: String,
    pub message: Option<String>,
}
