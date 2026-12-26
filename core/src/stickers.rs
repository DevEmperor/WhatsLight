//! Making stickers and keeping them in packs.

use std::path::PathBuf;

use engine::backend::Command;
use engine::model::StickerCrop;
use engine::more::Ask;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::app::App;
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
    /// Loads the pack a message shares and shows it
    ViewPack { message: String },
    AddPack { dir: PathBuf, name: String },
    SendPack { chat: String, dir: PathBuf },
    CreatePack { name: String },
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
                    self.sent(chat);
                }
                let crop = StickerCrop { x: 0, y: 0, side: u32::MAX };
                self.send(Command::MakeSticker { source: path, crop, transparent, emojis, chat, quoting });
            }
            StickerRequest::ViewPack { message } => {
                if let Some(chat) = self.open_chat.clone() {
                    self.toast("Opening sticker pack");
                    self.send(Command::ViewStickerPack { chat, message });
                }
            }
            StickerRequest::AddPack { dir, name } => self.send(Command::AddStickerPack { dir, name }),
            StickerRequest::SendPack { chat, dir } => {
                self.sent(&chat);
                self.send(Command::SendStickerPack { chat, dir });
            }
            StickerRequest::CreatePack { name } => self.send(Command::CreateStickerPack { name }),
            StickerRequest::DeletePack { dir } => self.send(Command::DeleteStickerPack { dir }),
            StickerRequest::FileSticker { pack, path, on } => {
                self.send(Command::SetStickerPack { pack, sticker: path, member: on });
            }
            StickerRequest::ImportPack { path } => self.send(Command::More(Ask::ImportStickers { path })),
            StickerRequest::ImportPackLink { link } => {
                self.toast("Loading sticker pack");
                self.send(Command::ImportStickerUrl { url: link });
            }
        }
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
