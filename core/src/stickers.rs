//! Making stickers and keeping them in packs.

use std::path::PathBuf;

use engine::backend::Command;
use engine::model::StickerCrop;
use engine::more::Ask;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::App;
use crate::language::tr;
use crate::requests::{Reply, target};

#[derive(Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub(crate) enum StickerRequest {
    /// The picture is a square already. With a chat the sticker goes there, otherwise to the favorites
    MakeSticker {
        path: PathBuf,
        transparent: bool,
        #[serde(default)]
        emojis: Vec<String>,
        #[serde(default)]
        chat: Option<String>,
        #[serde(default)]
        reply: Option<Reply>,
    },
    /// Whether the sticker of a message is among the favorites and in which packs, comes back as "sticker"
    AboutSticker { message: String },
    /// Loads the pack a message shares and shows it
    ViewPack { message: String },
    AddPack { dir: PathBuf, name: String },
    SendPack { chat: String, dir: PathBuf },
    /// Maybe with a first sticker
    CreatePack {
        name: String,
        #[serde(default)]
        with: Option<PathBuf>,
    },
    DeletePack { dir: PathBuf },
    /// Puts a sticker into an own pack or takes it out
    FileSticker { pack: PathBuf, path: PathBuf, on: bool },
    /// A .wastickers or .zip file
    ImportPack { path: PathBuf },
    /// A pack from signal.art
    ImportPackLink { link: String },
}

impl App {
    pub(crate) fn sticker(&mut self, request: StickerRequest) {
        match request {
            StickerRequest::MakeSticker { path, transparent, emojis, chat, reply } => {
                let quoting = chat.as_deref().and_then(|chat| target(reply, chat));
                if let Some(chat) = &chat {
                    self.sent(chat, false);
                }
                let crop = StickerCrop { x: 0, y: 0, side: u32::MAX };
                self.send(Command::MakeSticker { source: path, crop, transparent, emojis, chat, quoting });
            }
            StickerRequest::AboutSticker { message } => {
                self.stickers.asked = Some(message);
                self.send(Command::RecentStickers);
            }
            StickerRequest::ViewPack { message } => {
                if let Some(chat) = self.open_chat.clone() {
                    self.toast(tr("Opening sticker pack"));
                    self.send(Command::ViewStickerPack { chat, message });
                }
            }
            StickerRequest::AddPack { dir, name } => self.send(Command::AddStickerPack { dir, name }),
            StickerRequest::SendPack { chat, dir } => {
                self.send_out(&chat.clone(), Command::SendStickerPack { chat, dir });
            }
            StickerRequest::CreatePack { name, with } => {
                self.stickers.filling = with.map(|sticker| (name.clone(), sticker));
                self.send(Command::CreateStickerPack { name });
            }
            StickerRequest::DeletePack { dir } => self.send(Command::DeleteStickerPack { dir }),
            StickerRequest::FileSticker { pack, path, on } => {
                self.send(Command::SetStickerPack { pack, sticker: path, member: on });
            }
            StickerRequest::ImportPack { path } => self.send(Command::More(Ask::ImportStickers { path })),
            StickerRequest::ImportPackLink { link } => {
                self.toast(tr("Loading sticker pack"));
                self.send(Command::ImportStickerUrl { url: link });
            }
        }
    }

    /// The pack somebody made for a sticker is there now.
    pub(crate) fn fill_pack(&mut self) {
        let Some((name, sticker)) = &self.stickers.filling else { return };
        let Some(pack) = self.stickers.packs.iter().find(|pack| pack.local && pack.name == *name) else { return };
        let command = Command::SetStickerPack { pack: pack.dir.clone(), sticker: sticker.clone(), member: true };
        self.stickers.filling = None;
        self.send(command);
    }

    pub(crate) fn tell_sticker(&mut self, message: &str) {
        let Some((_, path)) = self.file_of(message) else { return };
        // A kept one is a copy with a name of its own
        let name = engine::more::sticker_name(&path);
        let same = |known: &&PathBuf| **known == path || name.is_some() && known.file_name().and_then(|file| file.to_str()) == name.as_deref();
        let packs: Vec<Value> = self
            .stickers
            .packs
            .iter()
            .filter(|pack| pack.local)
            .map(|pack| json!({ "dir": pack.dir, "name": pack.name, "inside": pack.stickers.iter().find(same) }))
            .collect();
        let favorite = self.stickers.favorites.iter().find(same);
        let view = json!({ "message": message, "path": path, "favorite": favorite, "packs": packs });
        self.out.event("sticker", view);
    }

    pub(crate) fn stickers_view(&self) -> Value {
        let known = &self.stickers;
        let order = &self.settings.pack_order;
        let mut packs: Vec<_> = known.packs.iter().collect();
        packs.sort_by_key(|pack| order.iter().position(|dir| pack.dir.as_os_str() == dir.as_str()).unwrap_or(usize::MAX));
        json!({
            "favorites": known.favorites, "recent": known.recent, "received": known.received,
            "packs": packs.into_iter().map(|pack| {
                json!({ "name": pack.name, "stickers": pack.stickers, "dir": pack.dir, "own": pack.local })
            }).collect::<Vec<_>>(),
            // What each sticker shows, to search for it
            "emojis": known.emojis,
        })
    }
}
