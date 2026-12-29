//! Media beyond one chat: the page with everything shared, how much of it lies on this computer, and folders of chats.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use engine::model::{Chat, MediaState, Message};
use engine::more::{Ask, Hunt, PAGE, StoredFile};
use engine::util;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::App;
use crate::language::{counted, locale, tr};
use crate::numbers;

/// Files from this size on are worth a look when space is short
const LARGE: u64 = 5 * 1024 * 1024;
const MOST_LARGE: usize = 100;
/// The limit for files is checked this often at most
const TRIM: Duration = Duration::from_secs(600);

#[derive(Default)]
pub(crate) struct Library {
    hunt: Hunt,
    pub messages: Vec<Message>,
    complete: bool,
    loaded: bool,
}

#[derive(Default)]
pub(crate) struct Media {
    pub library: Library,
    /// Chat and file of what the viewer shows. It reaches further back than the loaded messages
    pub seen: HashMap<String, (String, Option<PathBuf>)>,
    files: Option<Vec<StoredFile>>,
    trimmed: Option<Instant>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum MediaRequest {
    /// Everything shared in all chats. `kind` is "media", "document", "link" or "audio"
    Library { #[serde(default)] kind: String, #[serde(default)] sender: String, #[serde(default)] order: String },
    LibraryMore,
    LoadStorage,
    /// Deletes the files of a chat, or all of one kind if there is no chat
    DeleteChatFiles { #[serde(default)] chat: String, #[serde(default)] kinds: Vec<String> },
    DeleteFilesOf { messages: Vec<String> },
}

/// The kinds of files as the window names them.
fn group(kind: &str) -> &'static str {
    match kind {
        "image" => "photos",
        "video" => "videos",
        "audio" => "audio",
        "document" => "documents",
        _ => "other",
    }
}

impl App {
    pub(crate) fn media(&mut self, request: MediaRequest) {
        match request {
            MediaRequest::Library { kind, sender, order } => {
                let kind = if kind.is_empty() { "media".into() } else { kind };
                let hunt = Hunt { kind, sender, order, ..Hunt::default() };
                self.media.library = Library { hunt: hunt.clone(), ..Library::default() };
                self.tell_library();
                self.ask(Ask::Hunt(hunt));
            }
            MediaRequest::LibraryMore => {
                let library = &mut self.media.library;
                if library.loaded && !library.complete {
                    library.loaded = false;
                    library.hunt.skip = library.messages.len();
                    let hunt = library.hunt.clone();
                    self.ask(Ask::Hunt(hunt));
                }
            }
            MediaRequest::LoadStorage => self.ask(Ask::LoadFiles),
            MediaRequest::DeleteChatFiles { chat, kinds } => {
                self.delete_files(|file| {
                    (chat.is_empty() || file.chat == chat) && (kinds.is_empty() || kinds.iter().any(|kind| kind == group(&file.kind)))
                });
            }
            MediaRequest::DeleteFilesOf { messages } => {
                self.delete_files(|file| messages.contains(&file.id));
            }
        }
    }

    /// The chat of a message, also if the message itself is not loaded.
    pub(crate) fn chat_of(&self, id: &str) -> Option<String> {
        let files = self.media.files.iter().flatten();
        self.find(id)
            .map(|message| message.chat.clone())
            .or_else(|| self.media.seen.get(id).map(|(chat, _)| chat.clone()))
            .or_else(|| files.into_iter().find(|file| file.id == id).map(|file| file.chat.clone()))
    }

    fn delete_files(&mut self, chosen: impl Fn(&StoredFile) -> bool) {
        let files: Vec<_> = self.media.files.iter().flatten().filter(|file| chosen(file)).collect();
        let (count, size) = (files.len(), files.iter().map(|file| file.size).sum());
        let files = files.into_iter().map(|file| (file.chat.clone(), file.id.clone())).collect();
        if count > 0 {
            self.ask(Ask::DeleteFiles { files });
            let text = counted(count as u64, "1 file deleted, {size} free again", "{n} files deleted, {size} free again");
            self.toast(text.replace("{size}", &numbers::size(size)));
        }
    }

    /// Takes the result of a search if the library asked for it.
    pub(crate) fn library_found(&mut self, hunt: &Hunt, messages: Vec<Message>) -> Result<(), Vec<Message>> {
        let library = &mut self.media.library;
        if library.loaded || library.hunt.kind.is_empty() || *hunt != library.hunt {
            return Err(messages);
        }
        library.loaded = true;
        library.complete = messages.len() < PAGE;
        library.messages.extend(messages);
        self.tell_library();
        Ok(())
    }

    /// Keeps the library up to date when a file arrives. True if it shows this message.
    pub(crate) fn library_file(&mut self, id: &str, path: Option<&PathBuf>) {
        let Some(message) = self.media.library.messages.iter_mut().find(|message| message.id == id) else { return };
        if let Some(media) = message.content.media_mut() {
            media.path = path.cloned();
            media.state = MediaState::Idle;
            self.tell_library();
        }
    }

    pub(crate) fn tell_library(&mut self) {
        let library = &self.media.library;
        let rows: Vec<Value> = library
            .messages
            .iter()
            .filter(|message| self.chat(&message.chat).is_none_or(|chat| self.may_show(chat.locked)))
            .flat_map(|message| {
                let mut view = self.tile(message);
                view["chat"] = json!(message.chat);
                view["chatName"] = json!(self.title_of(&message.chat));
                view["from"] = json!(if message.from_me { tr("You").into() } else { self.person(&message.sender, message.sender_name.as_deref()) });
                if library.hunt.kind != "link" {
                    return vec![view];
                }
                let links = message.content.web_links().into_iter();
                links
                    .map(|(url, title)| {
                        let mut view = view.clone();
                        view["url"] = json!(url);
                        view["title"] = json!(title);
                        view
                    })
                    .collect()
            })
            .collect();
        let view = json!({
            "kind": library.hunt.kind, "sender": library.hunt.sender, "order": library.hunt.order,
            "loaded": library.loaded, "complete": library.complete, "items": rows,
        });
        self.out.set("library", &view);
    }

    pub(crate) fn files_measured(&mut self, files: Vec<StoredFile>) {
        self.media.files = Some(files);
        self.tell_files();
    }

    pub(crate) fn files_deleted(&mut self, gone: &[(String, String)]) {
        let gone: HashSet<_> = gone.iter().map(|(chat, id)| (chat.as_str(), id.as_str())).collect();
        let rows = self.conversations.values_mut().flat_map(|known| &mut known.messages);
        let others = self.views.iter_mut().filter_map(|view| view.info.as_mut());
        let shared = self.info.iter_mut().chain(others).filter_map(|info| info.shared.as_mut());
        let shared = shared.flat_map(|shared| shared.media.iter_mut().chain(&mut shared.docs));
        for message in rows.chain(shared).chain(&mut self.media.library.messages) {
            if gone.contains(&(message.chat.as_str(), message.id.as_str()))
                && let Some(media) = message.content.media_mut()
            {
                media.path = None;
                media.state = MediaState::Idle;
            }
        }
        self.timeline_changed = true;
        self.changes.side = true;
        if !self.media.library.messages.is_empty() {
            self.tell_library();
        }
    }

    /// Who uses how much, the largest first, and the files worth deleting.
    fn tell_files(&mut self) {
        let Some(files) = &self.media.files else { return };
        let mut chats: BTreeMap<&str, (u64, usize, BTreeMap<&str, u64>)> = BTreeMap::new();
        for file in files {
            let entry = chats.entry(&file.chat).or_default();
            entry.0 += file.size;
            entry.1 += 1;
            *entry.2.entry(group(&file.kind)).or_default() += file.size;
        }
        let mut chats: Vec<_> = chats.into_iter().collect();
        chats.sort_by_key(|(_, (size, ..))| std::cmp::Reverse(*size));
        let hidden = |id: &str| self.chat(id).is_some_and(|chat| !self.may_show(chat.locked));
        let kinds = |sizes: &BTreeMap<&str, u64>| -> Vec<Value> {
            ["photos", "videos", "audio", "documents", "other"]
                .iter()
                .filter_map(|kind| Some(json!({ "kind": kind, "size": numbers::size(*sizes.get(kind)?), "bytes": sizes[kind] })))
                .collect()
        };
        let rows: Vec<Value> = chats
            .iter()
            .filter(|(id, _)| !hidden(id))
            .map(|(id, (size, count, sizes))| {
                json!({
                    "id": id, "title": self.title_of(id), "group": self.chat(id).is_some_and(Chat::is_group),
                    "size": numbers::size(*size), "bytes": size, "files": count, "kinds": kinds(sizes),
                })
            })
            .collect();
        let mut large: Vec<&StoredFile> =
            files.iter().filter(|file| file.size >= LARGE && !hidden(&file.chat)).collect();
        large.sort_by_key(|file| std::cmp::Reverse(file.size));
        let large: Vec<Value> = large
            .into_iter()
            .take(MOST_LARGE)
            .map(|file| {
                json!({
                    "message": file.id, "chat": file.chat, "title": self.title_of(&file.chat), "kind": group(&file.kind),
                    "name": file.name, "path": file.path, "video": file.kind == "video",
                    "size": numbers::size(file.size), "bytes": file.size,
                    "time": util::chat_stamp(locale(), file.at),
                })
            })
            .collect();
        let total: u64 = files.iter().map(|file| file.size).sum();
        self.out.set("files", &json!({ "total": numbers::size(total), "bytes": total, "chats": rows, "large": large }));
    }

    /// Deletes the oldest files if there is a limit and it is reached, every now and then.
    pub(crate) fn trim_files(&mut self, now: bool) {
        let limit = self.settings.storage_limit;
        if limit > 0 && (now || self.media.trimmed.is_none_or(|last| last.elapsed() > TRIM)) {
            self.media.trimmed = Some(Instant::now());
            self.ask(Ask::TrimFiles { limit });
        }
    }

    /// Deletes the small pictures of earlier GIF searches. Those of kept GIFs stay.
    pub(crate) fn forget_gifs(&self) {
        let folder = self.dirs.cache.join("gifs");
        let kept = self.settings.gifs.iter().flat_map(|gif| [gif.still.clone(), gif.animated.clone()]).flatten().collect();
        std::thread::spawn(move || clear(&folder, &kept));
    }

    pub(crate) fn tell_folders(&mut self) {
        let folders = self.settings.folders.iter().map(|(chat, folder)| (chat.clone(), folder.into())).collect();
        self.ask(Ask::ChatFolders { folders });
    }
}

/// Deletes the files of a folder except some.
fn clear(folder: &Path, kept: &HashSet<PathBuf>) {
    for file in std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| entry.path()) {
        if file.is_file() && !kept.contains(&file) {
            let _ = std::fs::remove_file(file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_kept_gifs_stay() {
        let folder = tempfile::tempdir().unwrap();
        let file = |name: &str| {
            let path = folder.path().join(name);
            std::fs::write(&path, "x").unwrap();
            path
        };
        let (kept, found) = (file("kept.webp"), file("found.webp"));
        clear(folder.path(), &HashSet::from([kept.clone()]));
        assert!(kept.exists() && !found.exists());
        clear(&folder.path().join("missing"), &HashSet::new());
    }
}
