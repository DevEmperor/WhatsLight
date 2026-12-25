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
    /// "default", #rrggbb or a picture, empty follows the others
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
    /// "system", "light" or "dark"
    pub theme: String,
    pub zoom: f64,
    /// Width of the chat list in pixels, 0 follows the window
    pub list_width: f64,
    pub enter_sends: bool,
    /// Tell others while we type
    pub typing: bool,
    /// Which files are downloaded without asking
    pub auto_photos: bool,
    pub auto_audio: bool,
    pub auto_videos: bool,
    pub auto_documents: bool,
    /// Moving pictures play on their own
    pub animations: bool,
    /// ":-)" becomes an emoji
    pub emoticons: bool,
    /// Pictures are sent with 2560 instead of 1600 pixels
    pub hd: bool,
    /// Colour of the chat background, "default" or #rrggbb, one per theme
    pub wallpaper_light: String,
    pub wallpaper_dark: String,
    /// A picture of one's own behind the messages, instead of the colour
    pub wallpaper_picture: String,
    /// Colour of our own messages, "default" is the green of WhatsApp
    pub chat_theme: String,
    pub looks: BTreeMap<String, Look>,
    pub doodles: bool,
    /// The chat list gives its room to the open chat
    pub list_hidden: bool,

    /// No notification and no sound before this moment, -1 until it is turned off
    pub quiet_until: i64,
    pub notify_groups: bool,
    pub notify_reactions: bool,
    pub notify_calls: bool,
    /// Calls of people who are not in the contacts do not ring
    pub silence_unknown: bool,
    /// Calls filter out steady noise around the microphone
    pub noise_suppression: bool,
    /// Music and videos of other programs stop while a call goes on
    pub pause_media: bool,
    /// The window of a call stays in front of all others
    pub call_on_top: bool,
    /// The calls page shows nothing from before this moment
    pub calls_cleared: i64,
    /// Calls somebody took off the calls page, by the ids of their messages
    pub calls_hidden: Vec<String>,
    /// Name of a sound or path of a file, empty is the usual one. "none" is silent
    pub message_tone: String,
    pub group_tone: String,
    pub tones: BTreeMap<String, String>,
    pub notifications: bool,
    /// Name and text in notifications, not just "New message"
    pub previews: bool,
    pub message_sound: bool,
    pub group_sound: bool,
    pub outgoing_sound: bool,
    pub ringtone: bool,

    /// Closing the window keeps WhatsLight in the tray
    pub tray: bool,
    pub autostart: bool,
    pub start_hidden: bool,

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
    pub voice_speed: f32,
    pub voice_speeds: BTreeMap<String, f32>,
    /// The model that turns voice messages into text, and the language it is told, "" follows the system
    pub speech_model: String,
    pub speech_language: String,
    pub speech_languages: BTreeMap<String, String>,
    pub recent_emoji: Vec<String>,
    /// 0 is yellow, 1 to 5 are the skin tones
    pub skin_tone: u8,
    pub giphy_key: String,
    pub gifs: Vec<KeptGif>,
    /// A note in the chat when somebody's security code changes
    pub security_notices: bool,
    pub proxy: String,
    pub devices: engine::settings::DevicePreferences,
    pub filter: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            zoom: 1.0,
            list_width: 0.0,
            enter_sends: true,
            typing: true,
            auto_photos: true,
            auto_audio: true,
            auto_videos: false,
            auto_documents: false,
            animations: true,
            emoticons: true,
            hd: false,
            wallpaper_light: "default".into(),
            wallpaper_dark: "default".into(),
            wallpaper_picture: String::new(),
            chat_theme: "default".into(),
            looks: BTreeMap::new(),
            doodles: true,
            list_hidden: false,
            quiet_until: 0,
            notify_groups: true,
            notify_reactions: true,
            notify_calls: true,
            silence_unknown: false,
            noise_suppression: true,
            pause_media: true,
            call_on_top: false,
            calls_cleared: 0,
            calls_hidden: Vec::new(),
            message_tone: String::new(),
            group_tone: String::new(),
            tones: BTreeMap::new(),
            notifications: true,
            previews: true,
            message_sound: true,
            group_sound: true,
            outgoing_sound: true,
            ringtone: true,
            tray: true,
            autostart: false,
            start_hidden: false,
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
            voice_speed: 1.0,
            voice_speeds: BTreeMap::new(),
            speech_model: "cohere-transcribe-2-nano".into(),
            speech_language: String::new(),
            speech_languages: BTreeMap::new(),
            recent_emoji: Vec::new(),
            skin_tone: 0,
            giphy_key: String::new(),
            gifs: Vec::new(),
            security_notices: false,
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
