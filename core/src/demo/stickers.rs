//! Made-up stickers and GIFs.

use engine::model::{Gif, GifError, GifPage, StickerPack};
use engine::more::Ask;

use super::*;

#[derive(Default)]
pub(super) struct Shelf {
    favorites: Vec<PathBuf>,
    packs: Vec<StickerPack>,
    recent: Vec<PathBuf>,
}

impl Demo {
    fn sticker(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    pub(super) fn write_stickers(&mut self) {
        self.shelf.recent = vec![self.sticker("cat.jpg"), self.sticker("cake.jpg")];
        self.shelf.packs = vec![StickerPack {
            name: "Weekend".into(),
            dir: self.folder.join("pack-weekend"),
            stickers: vec![self.sticker("lake.jpg"), self.sticker("dinner.jpg")],
            local: true,
        }];
    }

    fn stickers_changed(&mut self) {
        let tag = |name: &str, emoji: &str| (self.sticker(name), vec![emoji.to_owned()]);
        let emojis = HashMap::from([tag("cat.jpg", "🐱"), tag("cake.jpg", "🍰"), tag("lake.jpg", "🏞️"), tag("dinner.jpg", "🍕")]);
        self.later(0, Event::Stickers {
            favorites: self.shelf.favorites.clone(),
            packs: self.shelf.packs.clone(),
            recent: self.shelf.recent.clone(),
            received: Vec::new(),
            emojis,
        });
    }

    pub(super) fn answer_sticker(&mut self, command: Command) {
        match command {
            Command::RecentStickers => {}
            Command::SaveSticker { path } => {
                self.shelf.favorites.retain(|known| *known != path);
                self.shelf.favorites.insert(0, path);
            }
            Command::ForgetSticker { path } => self.shelf.favorites.retain(|known| *known != path),
            Command::RemoveRecentSticker { path } => self.shelf.recent.retain(|known| *known != path),
            Command::SendSticker { chat, path, quoting } => {
                let media = media(path, "image/webp", (512, 512));
                self.send(&chat, Content::Sticker { media, animated: false, audio: None }, quoting.map(|reply| reply.id));
            }
            Command::MakeSticker { source, chat, quoting, .. } => {
                if let Some(chat) = chat {
                    return self.answer_sticker(Command::SendSticker { chat, path: source, quoting });
                }
                self.shelf.favorites.insert(0, source);
                self.later(0, Event::Info("Added to favorites".into()));
            }
            Command::ViewStickerPack { .. } => {
                let stickers = ["cat.jpg", "cake.jpg", "lake.jpg", "dinner.jpg", "street.jpg"].map(|name| self.sticker(name));
                let pack = StickerPack {
                    name: "Bookworms".into(),
                    dir: self.folder.join("pack-shared"),
                    stickers: stickers.into(),
                    local: false,
                };
                return self.later(400, Event::StickerPackPreview(Ok((pack, "Olivia Rossi".into()))));
            }
            Command::AddStickerPack { dir, name } => {
                let stickers = ["cat.jpg", "cake.jpg", "lake.jpg"].map(|name| self.sticker(name)).into();
                self.later(0, Event::Info(format!("Added sticker pack \"{name}\"")));
                self.shelf.packs.push(StickerPack { name, dir, stickers, local: false });
            }
            Command::SendStickerPack { chat, dir } => {
                let Some(pack) = self.shelf.packs.iter().find(|pack| pack.dir == dir) else { return };
                let (name, count) = (pack.name.clone(), pack.stickers.len() as u32);
                return self.send(&chat, Content::StickerPack { name, publisher: String::new(), count, caption: None }, None);
            }
            Command::CreateStickerPack { name } => {
                let dir = self.folder.join(format!("pack-{}", self.shelf.packs.len()));
                self.shelf.packs.push(StickerPack { name, dir, stickers: Vec::new(), local: true });
            }
            Command::DeleteStickerPack { dir } => self.shelf.packs.retain(|pack| pack.dir != dir),
            Command::SetStickerPack { pack, sticker, member } => {
                if let Some(pack) = self.shelf.packs.iter_mut().find(|known| known.dir == pack) {
                    pack.stickers.retain(|known| *known != sticker);
                    if member {
                        pack.stickers.push(sticker);
                    }
                }
            }
            Command::ImportStickerUrl { .. } | Command::More(Ask::ImportStickers { .. }) => {
                let name = "Signal friends".to_owned();
                self.shelf.packs.push(StickerPack {
                    name: name.clone(),
                    dir: self.folder.join("pack-imported"),
                    stickers: vec![self.sticker("street.jpg")],
                    local: false,
                });
                self.later(0, Event::Info(format!("Added sticker pack \"{name}\"")));
            }
            _ => return,
        }
        self.stickers_changed();
    }

    pub(super) fn answer_gifs(&mut self, query: String, offset: usize, request: u64) {
        if std::mem::take(&mut self.lose) {
            let error = GifError { message: "KLIPY rejected the key".into(), bad_key: true };
            return self.later(150, Event::Gifs { query, offset, request, results: Err(error) });
        }
        let gifs = ["cat.jpg", "lake.jpg", "cake.jpg", "street.jpg"]
            .into_iter()
            .filter(|name| query.is_empty() || name.contains(&query.to_lowercase()))
            .map(|name| Gif {
                id: name.into(),
                still: Some(self.sticker(name)),
                animated: None,
                animated_source: None,
                mp4: String::new(),
                width: 480,
                height: 360,
            })
            .collect();
        self.later(150, Event::Gifs { query, offset, request, results: Ok(GifPage { gifs, next_offset: None }) });
    }
}
