//! The programs WhatsLight calls, such as ffmpeg. The AppImage brings its own and says where they are, see
//! `packaging/appimage/launcher.c`. Otherwise they come from the system.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The one of the AppImage.
pub fn own(name: &str) -> Option<PathBuf> {
    let path = Path::new(&std::env::var_os("WHATSLIGHT_TOOLS")?).join(name);
    path.is_file().then_some(path)
}

/// WhatsLight itself goes without large pages of memory, see `app/desktop/savings.cpp`. What it starts would inherit that,
/// so programs that are not a part of it get them back.
#[cfg(target_os = "linux")]
pub fn with_large_pages(command: &mut Command) -> &mut Command {
    use std::os::unix::process::CommandExt;
    // Only one call to the system between fork and exec
    unsafe {
        command.pre_exec(|| {
            libc::prctl(libc::PR_SET_THP_DISABLE, 0, 0, 0, 0);
            Ok(())
        })
    }
}

pub fn command(name: &str) -> Command {
    own(name).map_or_else(|| Command::new(name), Command::new)
}
