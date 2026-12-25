//! What the user chose, in a readable file in the config folder.

use std::path::Path;

use serde::{Deserialize, Serialize};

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
    pub auto_download: bool,
    /// Colour of the chat background, "default" or #rrggbb, one per theme
    pub wallpaper_light: String,
    pub wallpaper_dark: String,
    pub doodles: bool,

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

    pub download_folder: Option<String>,
    pub keep_archived: bool,
    pub voice_speed: f32,
    /// The model that turns voice messages into text, and the language it is told, "" follows the system
    pub speech_model: String,
    pub speech_language: String,
    pub recent_emoji: Vec<String>,
    /// 0 is yellow, 1 to 5 are the skin tones
    pub skin_tone: u8,
    pub giphy_key: String,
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
            auto_download: true,
            wallpaper_light: "default".into(),
            wallpaper_dark: "default".into(),
            doodles: true,
            notifications: true,
            previews: true,
            message_sound: true,
            group_sound: true,
            outgoing_sound: true,
            ringtone: true,
            tray: true,
            autostart: false,
            start_hidden: false,
            download_folder: None,
            keep_archived: true,
            voice_speed: 1.0,
            speech_model: "cohere-transcribe-2-nano".into(),
            speech_language: String::new(),
            recent_emoji: Vec::new(),
            skin_tone: 0,
            giphy_key: String::new(),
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
