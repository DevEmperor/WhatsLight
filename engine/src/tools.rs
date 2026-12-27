//! The programs WhatsLight calls, such as ffmpeg. The AppImage brings its own and says where they are, see
//! `packaging/appimage/launcher.c`. Otherwise they come from the system.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The one of the AppImage.
pub fn own(name: &str) -> Option<PathBuf> {
    let path = Path::new(&std::env::var_os("WHATSLIGHT_TOOLS")?).join(name);
    path.is_file().then_some(path)
}

pub fn command(name: &str) -> Command {
    own(name).map_or_else(|| Command::new(name), Command::new)
}
