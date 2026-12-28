//! WhatsApp without an interface: connection, archive, media and calls.
//!
//! Most files come from ZapFast and keep its names and paths, so its fixes can be merged (see
//! `tools/update-engine.sh`). The interface sends a [`backend::Command`] and receives [`backend::Event`]s.
//!
//! `a11y`, `app`, `bounded_image`, `notify`, `ui` and `updates` are ours. They replace ZapFast's interface modules of
//! the same name and hold only what the engine uses of them.

// Some functions of ZapFast's files only have callers in its interface. They stay, so a merge has less to resolve.
#![allow(dead_code)]

pub mod a11y;
pub mod animation;
pub mod app;
pub mod app_lock;
pub mod archive;
pub mod audio;
pub mod backend;
pub mod blocking;
mod bounded_image;
pub mod call_audio;
pub mod call_diag;
pub mod calls;
pub mod camera;
pub mod diagnostics;
pub mod downloaded;
pub mod ear;
pub mod first_page;
pub mod group_admin;
pub mod i18n;
pub mod klipy;
pub mod lottie;
pub mod markup;
pub mod mentions;
pub mod model;
pub mod more;
pub mod new_group;
pub mod notify;
pub mod odd_links;
pub mod opener;
pub mod paths;
pub mod privacy;
pub mod proxy;
pub mod safety;
pub mod screen;
pub mod settings;
pub mod sounds;
pub mod sticker_meta;
pub mod target;
pub mod timestretch;
pub mod tls;
pub mod tools;
pub mod transport;
pub mod ui;
pub mod updates;
pub mod util;
pub mod video;
pub mod video_rate;
pub mod voice;
pub mod wallpaper;
