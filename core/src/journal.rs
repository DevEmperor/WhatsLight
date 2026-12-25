//! The log: `whatslight.log` in the folder of the data, new with every start, and the terminal.
//!
//! No line may hold what somebody wrote. The WhatsApp library quotes parts of the protocol, so its lines are replaced
//! by a fixed description of what went wrong.

use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use engine::diagnostics::{is_protocol_target, protocol_summary};
use log::{Level, LevelFilter, Log, Metadata, Record};

/// Enough for a day, a broken connection must not fill the disk
const LARGEST: usize = 2 * 1024 * 1024;

static JOURNAL: OnceLock<Journal> = OnceLock::new();

struct Journal {
    file: Mutex<Option<(File, usize)>>,
    verbose: bool,
}

impl Log for Journal {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        let ours = metadata.target().starts_with("whatslight") || metadata.target().starts_with("engine");
        let most = match (self.verbose, ours) {
            (true, true) => Level::Debug,
            (true, false) | (false, true) => Level::Info,
            (false, false) => Level::Warn,
        };
        metadata.level() <= most
    }

    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let library = is_protocol_target(record.target()) || is_protocol_target(record.module_path().unwrap_or_default());
        let text = if library { protocol_summary(&record.args().to_string()).into_owned() } else { record.args().to_string() };
        let line = format!("{} {:5} {}: {text}\n", jiff::ZonedDateTime::now().strftime("%F %T"), record.level(), record.target());
        eprint!("{line}");
        let Ok(mut file) = self.file.lock() else { return };
        if let Some((file, written)) = file.as_mut()
            && *written < LARGEST
        {
            *written += line.len();
            let _ = file.write_all(line.as_bytes());
        }
    }

    fn flush(&self) {}
}

/// Starts the log. Without a file only the terminal gets the lines.
pub(crate) fn start(file: Option<&Path>) {
    let file = file.and_then(|path| {
        use std::os::unix::fs::OpenOptionsExt;
        File::options().create(true).write(true).truncate(true).mode(0o600).open(path).ok()
    });
    let verbose = std::env::var_os("WHATSLIGHT_VERBOSE").is_some();
    let journal = JOURNAL.get_or_init(|| Journal { file: Mutex::new(None), verbose });
    if let Ok(mut known) = journal.file.lock() {
        *known = file.map(|file| (file, 0));
    }
    if log::set_logger(journal).is_ok() {
        log::set_max_level(if verbose { LevelFilter::Debug } else { LevelFilter::Info });
    }
}
