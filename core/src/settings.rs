//! What the user chose, in a readable file in the config folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use engine::model::Gif;
use serde::{Deserialize, Serialize};

/// How one chat looks, where it differs from the others.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Look {
    /// Name of a chat theme, empty follows the others
    pub theme: String,
    /// As [`Settings::wallpaper`], empty follows the others
    pub wallpaper: String,
}

/// A GIF kept for later.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct KeptGif {
    pub id: String,
    pub still: Option<PathBuf>,
    pub animated: Option<PathBuf>,
    pub animated_source: Option<(String, String)>,
    pub mp4: String,
    pub width: u32,
    pub height: u32,
}

impl KeptGif {
    pub fn of(gif: &Gif) -> Self {
        Self {
            id: gif.id.clone(),
            still: gif.still.clone(),
            animated: gif.animated.clone(),
            animated_source: gif.animated_source.clone(),
            mp4: gif.mp4.clone(),
            width: gif.width,
            height: gif.height,
        }
    }

    /// Its small pictures may have left the cache since.
    pub fn gif(&self) -> Gif {
        let here = |path: &Option<PathBuf>| path.clone().filter(|path| path.exists());
        Gif {
            id: self.id.clone(),
            still: here(&self.still),
            animated: here(&self.animated),
            animated_source: self.animated_source.clone(),
            mp4: self.mp4.clone(),
            width: self.width,
            height: self.height,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    /// Code of the language of the app, or "system". The window reads it when it starts
    pub language: String,
    pub spelling: bool,
    /// Codes such as "de_DE". Without any it is those of the desktop and of the app, see app/desktop/spelling.h
    pub spelling_languages: Vec<String>,
    /// "system", "light" or "dark"
    pub theme: String,
    /// #rrggbb for everything that is green otherwise, empty for the green of WhatsApp
    pub accent: String,
    pub zoom: f64,
    /// How far a turn of the wheel or a swipe goes, 1 is usual
    pub scroll_speed: f64,
    /// Width of the chat list in pixels, 0 follows the window
    pub list_width: f64,
    pub enter_sends: bool,
    /// So many seconds a message waits before it is really sent and can be taken back, 0 sends it at once
    pub undo_send: u32,
    /// Addresses lose what only says who clicked them, when they are pasted or opened
    pub clean_links: bool,
    /// Tell others while we type
    pub typing: bool,
    /// When others hear that we read their messages: once a chat is "opened", once it is "answered", or "never"
    pub receipts: String,
    /// The same for single chats that differ
    pub receipts_for: BTreeMap<String, String>,
    /// Tell others that we listened to their voice messages
    pub played_receipts: bool,
    /// Tell others that we saw their status updates
    pub status_receipts: bool,
    /// Others see "online" while the window is in use
    pub appear_online: bool,
    /// Which files are downloaded without asking
    pub auto_photos: bool,
    pub auto_audio: bool,
    pub auto_videos: bool,
    pub auto_documents: bool,
    /// Moving pictures play on their own
    pub animations: bool,
    /// Chats, menus and dialogs slide and fade in
    pub motion: bool,
    /// ":-)" becomes an emoji
    pub emoticons: bool,
    /// Pictures are sent with 2560 instead of 1600 pixels
    pub hd: bool,
    /// Behind the messages: "default" is the colour of the chat theme, otherwise #rrggbb or the path of a picture
    pub wallpaper: String,
    /// Colour of our own messages, one of `qml/Looks.qml`. "default" is the green of WhatsApp
    pub chat_theme: String,
    pub looks: BTreeMap<String, Look>,
    pub doodles: bool,
    /// Lower rows in the chat list
    pub compact_list: bool,
    /// The chat list gives its room to the open chat
    pub list_hidden: bool,
    /// WhatsLight draws the title bar itself
    pub own_frame: bool,

    /// No notification and no sound before this moment, -1 until it is turned off
    pub quiet_until: i64,
    pub notify_groups: bool,
    /// After a notification a group stays quiet for a while
    pub calm_groups: bool,
    pub notify_reactions: bool,
    /// The emoji a notification offers as an answer, empty for none
    pub quick_reaction: String,
    pub notify_calls: bool,
    /// Calls of people who are not in the contacts do not ring
    pub silence_unknown: bool,
    /// Calls filter out steady noise around the microphone
    pub noise_suppression: bool,
    /// Music and videos of other programs stop while a call goes on
    pub pause_media: bool,
    /// The window of a call stays in front of all others
    pub call_on_top: bool,
    /// The calls page shows nothing from before this moment, by account
    pub calls_cleared: BTreeMap<String, i64>,
    /// When the last backup was made, by account
    pub backed_up: BTreeMap<String, i64>,
    /// Calls somebody took off the calls page, by the ids of their messages
    pub calls_hidden: Vec<String>,
    /// Name of a sound or path of a file, "none" is silent
    pub message_tone: String,
    pub group_tone: String,
    pub tones: BTreeMap<String, String>,
    pub notifications: bool,
    /// Name and text in notifications, not just "New message"
    pub previews: bool,
    pub outgoing_sound: bool,
    pub ringtone: bool,

    /// Closing the window keeps WhatsLight in the tray
    pub tray: bool,
    /// The icon there has one colour, that of the other icons beside it
    pub tray_plain: bool,
    /// Its dot is only there for messages from while nobody looked at WhatsLight, not for everything unread
    pub tray_new: bool,
    /// When the first of those messages came, by account. So the dot is still there after a new start
    pub unseen_since: BTreeMap<String, i64>,
    pub autostart: bool,
    /// The search of the start menu finds chats by their names
    pub desktop_search: bool,
    /// Asks GitHub once a day for a newer version
    pub updates: bool,

    /// Asked for when WhatsLight starts and after a while without use, as a salted hash
    pub app_lock: String,
    /// Minutes without use before it locks, 0 only on request
    pub lock_after: u32,
    /// Opens the locked chats, as a salted hash
    pub chat_lock: String,
    /// The chat list does not mention locked chats, typing the code into its search opens them
    pub locked_hidden: bool,
    /// Blurs the chats while another window is in use
    pub privacy_screen: bool,

    pub download_folder: Option<String>,
    /// Files of these chats go to a folder of their own
    pub folders: BTreeMap<String, String>,
    /// So many bytes of downloaded files stay on this computer, 0 is all of them
    pub storage_limit: u64,
    /// GIFs play as soon as they are seen
    pub auto_gifs: bool,
    pub keep_archived: bool,
    /// Messages others delete for everyone can be shown again
    pub keep_deleted: bool,
    /// So can profile pictures from before
    pub keep_portraits: bool,
    pub voice_speed: f32,
    pub voice_speeds: BTreeMap<String, f32>,
    /// Turn new incoming voice messages into text as they arrive
    pub auto_transcribe: bool,
    /// The model that turns voice messages into text
    pub speech_model: String,
    /// What it runs on: "cpu" or the id of a graphics card, "" takes the best
    pub speech_device: String,
    /// Minutes after which an unused model leaves the memory, 0 is right after every message, -1 keeps it
    pub speech_unload: i32,
    /// How long every model takes on a device here for a second of sound
    pub speech_paces: BTreeMap<String, f32>,
    pub recent_emoji: Vec<String>,
    /// Folders of sticker packs in the order they are shown, others follow
    pub pack_order: Vec<String>,
    /// 0 is yellow, 1 to 5 are the skin tones
    pub skin_tone: u8,
    /// Own key for the GIF search, "" uses the one of the build
    pub klipy_key: String,
    pub gifs: Vec<KeptGif>,
    /// A note in the chat when somebody's security code changes
    pub security_notices: bool,
    /// The phone is asked for all chats when it links this computer
    pub full_history: bool,
    /// The phone is asked for older messages now and then, although nobody scrolled that far
    pub fill_archive: bool,
    pub proxy: String,
    pub devices: engine::settings::DevicePreferences,
    pub filter: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: "system".into(),
            spelling: true,
            spelling_languages: Vec::new(),
            theme: "system".into(),
            accent: String::new(),
            zoom: 1.0,
            scroll_speed: 1.0,
            list_width: 0.0,
            enter_sends: true,
            undo_send: 0,
            clean_links: false,
            typing: true,
            receipts: "opened".into(),
            receipts_for: BTreeMap::new(),
            played_receipts: true,
            status_receipts: true,
            appear_online: true,
            auto_photos: true,
            auto_audio: true,
            auto_videos: false,
            auto_documents: false,
            animations: true,
            motion: true,
            emoticons: true,
            hd: false,
            wallpaper: "default".into(),
            chat_theme: "default".into(),
            looks: BTreeMap::new(),
            doodles: true,
            compact_list: false,
            list_hidden: false,
            own_frame: false,
            quiet_until: 0,
            notify_groups: true,
            calm_groups: false,
            notify_reactions: true,
            quick_reaction: "👍".into(),
            notify_calls: true,
            silence_unknown: false,
            noise_suppression: true,
            pause_media: true,
            call_on_top: false,
            calls_cleared: BTreeMap::new(),
            backed_up: BTreeMap::new(),
            calls_hidden: Vec::new(),
            message_tone: "message".into(),
            group_tone: "message".into(),
            tones: BTreeMap::new(),
            notifications: true,
            previews: true,
            outgoing_sound: true,
            ringtone: true,
            tray: true,
            tray_plain: false,
            tray_new: true,
            unseen_since: BTreeMap::new(),
            updates: true,
            autostart: false,
            desktop_search: true,
            app_lock: String::new(),
            locked_hidden: false,
            lock_after: 0,
            chat_lock: String::new(),
            privacy_screen: false,
            download_folder: None,
            folders: BTreeMap::new(),
            storage_limit: 0,
            auto_gifs: false,
            keep_archived: true,
            keep_deleted: true,
            keep_portraits: true,
            voice_speed: 1.0,
            voice_speeds: BTreeMap::new(),
            auto_transcribe: false,
            speech_model: String::new(),
            speech_device: String::new(),
            speech_unload: 3,
            speech_paces: BTreeMap::new(),
            recent_emoji: Vec::new(),
            pack_order: Vec::new(),
            skin_tone: 0,
            klipy_key: String::new(),
            gifs: Vec::new(),
            security_notices: false,
            full_history: false,
            fill_archive: false,
            proxy: String::new(),
            devices: Default::default(),
            filter: "all".into(),
        }
    }
}

impl Settings {
    /// A file that cannot be read is kept next to the new one instead of being overwritten.
    pub fn load(file: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(file) else {
            return Self::default();
        };
        match serde_json::from_str(&text) {
            Ok(settings) => settings,
            Err(error) => {
                log::warn!("the settings could not be read: {error}");
                let _ = std::fs::rename(file, file.with_extension("json.broken"));
                Self::default()
            }
        }
    }

    pub fn save(&self, file: &Path) {
        let result = serde_json::to_string_pretty(self).map_err(std::io::Error::other).and_then(|text| {
            if let Some(folder) = file.parent() {
                std::fs::create_dir_all(folder)?;
            }
            // First next to it, so a full disk cannot leave half a file
            let fresh = file.with_extension("json.new");
            std::fs::write(&fresh, text)?;
            std::fs::rename(&fresh, file)
        });
        if let Err(error) = result {
            log::warn!("the settings could not be saved: {error}");
        }
    }

    /// Changes one value by its name. A name or a value that does not fit changes nothing.
    pub fn change(&mut self, name: &str, value: serde_json::Value) -> bool {
        let Ok(serde_json::Value::Object(mut all)) = serde_json::to_value(&*self) else {
            return false;
        };
        if !all.contains_key(name) {
            return false;
        }
        all.insert(name.to_owned(), value);
        match serde_json::from_value::<Self>(all.into()) {
            Ok(changed) if changed != *self => {
                *self = changed;
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_change_by_name_and_survive_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("deep/settings.json");
        let mut settings = Settings::load(&file);
        assert!(!settings.auto_transcribe);
        assert!(settings.change("auto_transcribe", true.into()));
        assert!(settings.change("zoom", 1.25.into()));
        assert!(!settings.change("zoom", "large".into()));
        assert!(!settings.change("unknown", 1.into()));
        settings.save(&file);
        assert_eq!(Settings::load(&file), settings);

        std::fs::write(&file, "{ broken").unwrap();
        assert_eq!(Settings::load(&file), Settings::default());
        assert!(file.with_extension("json.broken").exists());
    }
}
