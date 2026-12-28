//! Lets somebody look at their real account with a development build, for `tools/real.sh`, without anybody else noticing.
//!
//! Everything the window wants from the engine passes here. What only reads goes through. What writes, reacts or deletes
//! goes through for the chat with oneself alone. The rest is held back and noted in the log: messages to others, read
//! receipts, seen status updates, being online, calls, and every change to chats, groups, the account and the settings.

use engine::backend::Command;
use engine::more::Ask;

/// Whether somebody only looks.
pub(crate) fn wanted() -> bool {
    std::env::var_os("WHATSLIGHT_ONLY_LOOK").is_some_and(|value| !value.is_empty())
}

/// What a command is called, without anything that is in it.
pub(crate) fn name(command: &Command) -> String {
    let words = |text: String| text.split(|letter: char| !letter.is_ascii_alphanumeric()).next().unwrap_or_default().to_owned();
    match command {
        Command::More(ask) => words(format!("{ask:?}")),
        _ => words(format!("{command:?}")),
    }
}

/// Whether this may reach the engine. `mine` says if a chat is the one with oneself.
pub(crate) fn passes(command: &Command, mine: impl Fn(&str) -> bool) -> bool {
    match command {
        Command::SendText { chat, .. }
        | Command::SendFiles { chat, .. }
        | Command::SendVoice { chat, .. }
        | Command::SendSticker { chat, .. }
        | Command::SendLocation { chat, .. }
        | Command::SaveDraft { chat, .. }
        | Command::SaveTranscript { chat, .. }
        | Command::EditText { chat, .. }
        | Command::Revoke { chat, .. }
        | Command::DeleteLocal { chat, .. }
        | Command::React { chat, .. }
        | Command::SetStar { chat, .. }
        | Command::MarkRead { chat, .. } => mine(chat),
        Command::More(ask) => match ask {
            Ask::Retry { chat, .. }
            | Ask::PinFor { chat, .. }
            | Ask::EditCaption { chat, .. }
            | Ask::SendPollWith { chat, .. }
            | Ask::SendEvent { chat, .. }
            | Ask::SendPlace { chat, .. }
            | Ask::Schedule { chat, .. }
            | Ask::Unschedule { chat, .. }
            | Ask::Remind { chat, .. }
            | Ask::ForgetReminder { chat, .. } => mine(chat),
            Ask::SendSet(files) => mine(&files.chat),
            Ask::LoadScheduled
            | Ask::BrowseChannels { .. }
            | Ask::LoadJoinRequests { .. }
            | Ask::LoadTags { .. }
            | Ask::LoadAccount
            | Ask::LoadPerson { .. }
            | Ask::LoadSecurityCode { .. }
            | Ask::LoadUsername
            | Ask::LoadExcept { .. }
            | Ask::LoadLimits
            | Ask::LoadStatusViewers { .. }
            | Ask::LoadStatusAudience
            | Ask::StatusAgain { .. }
            | Ask::LoadInsights { .. }
            | Ask::LoadFollowers { .. }
            | Ask::LoadChannelPosts { .. }
            | Ask::LoadChannel { .. }
            | Ask::WatchOnline { .. }
            | Ask::LoadReminders
            | Ask::LoadMarks
            | Ask::LoadMarkedWith { .. }
            | Ask::LoadVersions { .. }
            | Ask::LoadDeleted
            | Ask::LoadPortraits { .. }
            | Ask::LoadFiles
            | Ask::ShowDeleted { .. }
            | Ask::Readers { .. }
            | Ask::FindDay { .. }
            | Ask::Hunt { .. }
            | Ask::KeepDeleted { .. }
            | Ask::KeepPortraits { .. }
            | Ask::ChatFolders { .. } => true,
            _ => false,
        },
        Command::FetchBlocklist
        | Command::FetchLinkPreview { .. }
        | Command::ForwardLimit { .. }
        | Command::WatchReceipts(_)
        | Command::LoadChat { .. }
        | Command::LoadPins { .. }
        | Command::LoadChatMedia { .. }
        | Command::Download { .. }
        | Command::DownloadMotion { .. }
        | Command::FetchVideoPreview { .. }
        | Command::FetchAvatar { .. }
        | Command::LoadUntil { .. }
        | Command::SearchMessages { .. }
        | Command::SearchChatMessages { .. }
        | Command::LoadTranscripts
        | Command::LoadStarred
        | Command::LoadStarredIn { .. }
        | Command::ListChatShared { .. }
        | Command::LoadCallLog
        | Command::LoadStatuses
        | Command::FetchStatusMedia { .. }
        | Command::RefreshCallDevices
        | Command::RecentStickers
        | Command::LoadStorageStats { .. }
        | Command::FetchAccountPrivacy
        | Command::RefreshCommunities
        | Command::SetLocale(_)
        | Command::SetProxy(_)
        | Command::SetDownloadFolder(_)
        | Command::SetPreferredDevices(_)
        // Only what this computer does with new messages, as chosen before
        | Command::SetKeepChatsArchived(_)
        | Command::SetOnline(false)
        | Command::Reconnect
        | Command::Shutdown => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: &str = "447700900100@s.whatsapp.net";
    const EMMA: &str = "447700900101@s.whatsapp.net";

    #[test]
    fn only_the_chat_with_oneself_is_written_to() {
        let mine = |chat: &str| chat == ME;
        let text = |chat: &str| Command::SendText {
            chat: chat.into(),
            text: "Hello".into(),
            quoting: None,
            mentions: Vec::new(),
            preview: None,
        };
        assert!(passes(&text(ME), mine));
        assert!(!passes(&text(EMMA), mine));
        // Also when it is somebody else's turn only among others
        let forward = Command::Forward { from_chat: ME.into(), messages: vec!["1".into()], to_chats: vec![ME.into(), EMMA.into()] };
        assert!(!passes(&forward, mine));
        assert!(!passes(&Command::MarkRead { chat: EMMA.into(), receipts: false }, mine));
        assert!(!passes(&Command::Composing { chat: ME.into(), composing: true }, mine));
        assert!(!passes(&Command::SetOnline(true), mine));
        assert!(passes(&Command::SetOnline(false), mine));
        assert!(!passes(&Command::Unlink, mine));
        assert!(!passes(&Command::More(Ask::ReadQuietly { chat: EMMA.into(), noted: true }), mine));
        assert!(passes(&Command::LoadStatuses, mine));
    }
}
