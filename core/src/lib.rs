//! The state of the app: which chats exist, what is open, what a row shows. It sits between the engine, which talks to
//! WhatsApp, and the window, which only draws.
//!
//! Everything here runs on its own thread. The window sends requests as JSON and gets back what changed, also as JSON,
//! so a busy archive or a long list never holds up a frame.

mod accounts;
mod app;
mod calls;
mod chats;
mod closed;
mod dates;
mod demo;
mod emoji;
mod events;
mod extra;
mod guard;
mod held;
mod info;
mod journal;
mod keep;
mod language;
mod links;
mod media;
mod more;
mod names;
mod numbers;
mod output;
mod panes;
mod pictures;
mod requests;
mod settings;
mod speech;
mod stickers;
mod text;
mod timeline;
mod voice;

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::mpsc::{Sender, channel};

pub(crate) enum Input {
    Request(String),
    Wake,
    /// With the account it belongs to
    Speech(std::sync::Arc<str>, speech::News),
    Stop,
}

/// What the window wants to know when it starts the core.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    /// Made-up chats, no connection and no files of the user
    pub demo: bool,
    /// The demo shows the QR code instead
    pub unlinked: bool,
    /// Another folder for all data, for tests
    pub folder: Option<String>,
}

/// Gets called from the core's thread with a JSON array of changes. The text is only valid during the call.
pub type Changed = extern "C" fn(context: *mut c_void, json: *const c_char, length: usize);
/// Gets called with one picture of a video call, premultiplied RGBA. `slot` is "local", "remote" or a person's id.
pub type Frame = extern "C" fn(context: *mut c_void, slot: *const c_char, width: u32, height: u32, rgba: *const u8);

#[derive(Clone, Copy)]
pub(crate) struct Window {
    context: *mut c_void,
    changed: Changed,
    frame: Frame,
}

// The context is an object of the window that outlives the core and only posts to the main thread.
unsafe impl Send for Window {}

impl Window {
    pub(crate) fn changed(&self, json: &str) {
        if let Ok(text) = CString::new(json) {
            (self.changed)(self.context, text.as_ptr(), json.len());
        }
    }

    pub(crate) fn frame(&self, slot: &str, image: Option<&egui::ColorImage>) {
        let Ok(slot) = CString::new(slot) else { return };
        match image {
            Some(image) => (self.frame)(
                self.context,
                slot.as_ptr(),
                image.width() as u32,
                image.height() as u32,
                image.as_raw().as_ptr(),
            ),
            None => (self.frame)(self.context, slot.as_ptr(), 0, 0, std::ptr::null()),
        }
    }
}

pub struct Core {
    inputs: Sender<Input>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn text<'a>(pointer: *const c_char) -> Option<&'a str> {
    if pointer.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(pointer) }.to_str().ok()
}

/// Starts the core. `options` is JSON, see [`Options`].
#[unsafe(no_mangle)]
pub extern "C" fn whatslight_start(
    options: *const c_char,
    context: *mut c_void,
    changed: Changed,
    frame: Frame,
) -> *mut Core {
    let options = text(options)
        .and_then(|json| serde_json::from_str(json).ok())
        .unwrap_or_default();
    let window = Window { context, changed, frame };
    let (inputs, received) = channel();
    let wake = inputs.clone();
    let thread = std::thread::Builder::new()
        .name("whatslight-core".into())
        .spawn(move || accounts::run(options, window, wake, received))
        .ok();
    Box::into_raw(Box::new(Core { inputs, thread }))
}

/// Sends a request, see [`requests::Request`].
///
/// # Safety
/// `core` comes from [`whatslight_start`] and was not stopped yet, `json` ends with a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_send(core: *mut Core, json: *const c_char) {
    if let (Some(core), Some(json)) = (unsafe { core.as_ref() }, text(json)) {
        let _ = core.inputs.send(Input::Request(json.to_owned()));
    }
}

/// Disconnects, waits a few seconds at most for the last messages and frees the core.
///
/// # Safety
/// `core` comes from [`whatslight_start`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_stop(core: *mut Core) {
    if core.is_null() {
        return;
    }
    let mut core = unsafe { Box::from_raw(core) };
    let _ = core.inputs.send(Input::Stop);
    if let Some(thread) = core.thread.take() {
        let _ = thread.join();
    }
}

/// Copies the small preview of a message, a JPEG, into a buffer the caller frees with [`whatslight_free`]. Works from any
/// thread. Returns null if there is none.
///
/// # Safety
/// `key` ends with a zero byte, `length` points to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_thumbnail(key: *const c_char, length: *mut usize) -> *mut u8 {
    let Some(bytes) = text(key).and_then(pictures::thumbnail) else {
        return std::ptr::null_mut();
    };
    unsafe { *length = bytes.len() };
    Box::into_raw(bytes.to_vec().into_boxed_slice()).cast()
}

/// Chooses the language of everything, by its code or from those of the desktop, which are separated by commas. Before
/// [`whatslight_start`], and only once. Returns [`language::everything`] as JSON, to be freed with [`whatslight_free`].
///
/// # Safety
/// Both texts end with a zero byte, `length` points to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_language(wanted: *const c_char, desktop: *const c_char, length: *mut usize) -> *mut u8 {
    language::choose(text(wanted).unwrap_or_default(), text(desktop).unwrap_or_default());
    let json = language::everything().to_string().into_bytes().into_boxed_slice();
    unsafe { *length = json.len() };
    Box::into_raw(json).cast()
}

/// Which form of a text a number takes in a language.
///
/// # Safety
/// `language` ends with a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_plural(language: *const c_char, number: u64) -> usize {
    language::plural(text(language).unwrap_or_default(), number)
}

/// All emoji for the picker as JSON, to be freed with [`whatslight_free`].
///
/// # Safety
/// `length` points to writable memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_emoji(length: *mut usize) -> *mut u8 {
    let json = emoji::list().to_string().into_bytes().into_boxed_slice();
    unsafe { *length = json.len() };
    Box::into_raw(json).cast()
}

/// Whether the owner of an RSA key has signed this data, with PKCS #1 v1.5 and SHA-256. `key` is the public key in the
/// form of PKCS #1.
///
/// # Safety
/// All three point to as many bytes as they say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_signed(
    key: *const u8,
    key_length: usize,
    data: *const u8,
    data_length: usize,
    signature: *const u8,
    signature_length: usize,
) -> bool {
    if [key, data, signature].iter().any(|bytes| bytes.is_null()) {
        return false;
    }
    let (key, data, signature) = unsafe {
        (
            std::slice::from_raw_parts(key, key_length),
            std::slice::from_raw_parts(data, data_length),
            std::slice::from_raw_parts(signature, signature_length),
        )
    };
    ring::signature::UnparsedPublicKey::new(&ring::signature::RSA_PKCS1_2048_8192_SHA256, key)
        .verify(data, signature)
        .is_ok()
}

/// # Safety
/// `bytes` and `length` come from the same call of [`whatslight_thumbnail`] or [`whatslight_emoji`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_free(bytes: *mut u8, length: usize) {
    if !bytes.is_null() {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes, length)) });
    }
}

/// A decoded sticker or GIF. All pictures have the same size.
pub struct Animation {
    frames: Vec<(egui::ColorImage, std::time::Duration)>,
}

/// Decodes a sticker or GIF, slow enough to belong on a thread of its own. `still` stops after the first picture.
///
/// # Safety
/// `path` ends with a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_animation_open(path: *const c_char, still: bool) -> *mut Animation {
    let Some(path) = text(path).map(std::path::Path::new) else {
        return std::ptr::null_mut();
    };
    let frames = if still { None } else { engine::animation::frames(path) }
        .map(|decoded| decoded.frames)
        .filter(|frames| !frames.is_empty())
        .or_else(|| Some(vec![(engine::animation::first_frame(path)?, std::time::Duration::ZERO)]));
    match frames {
        Some(frames) => Box::into_raw(Box::new(Animation { frames })),
        None => std::ptr::null_mut(),
    }
}

/// A picture out of a video, at most `side` pixels long, as an animation that does not move. Slow as well.
///
/// # Safety
/// `path` ends with a zero byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_video_still(path: *const c_char, side: u32) -> *mut Animation {
    let still = text(path).and_then(|path| engine::animation::video_still(std::path::Path::new(path), side));
    still.map_or(std::ptr::null_mut(), |still| {
        let size = [still.width() as usize, still.height() as usize];
        let image = egui::ColorImage::from_rgba_unmultiplied(size, still.as_raw());
        Box::into_raw(Box::new(Animation { frames: vec![(image, std::time::Duration::ZERO)] }))
    })
}

/// One picture of an animation, premultiplied RGBA, valid until [`whatslight_animation_close`].
#[repr(C)]
pub struct AnimationFrame {
    pub rgba: *const u8,
    pub width: u32,
    pub height: u32,
    pub milliseconds: u32,
}

/// # Safety
/// `animation` comes from [`whatslight_animation_open`] and is still open.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_animation_length(animation: *const Animation) -> usize {
    unsafe { animation.as_ref() }.map_or(0, |animation| animation.frames.len())
}

/// # Safety
/// `animation` comes from [`whatslight_animation_open`] and is still open.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_animation_frame(animation: *const Animation, index: usize) -> AnimationFrame {
    let frame = unsafe { animation.as_ref() }.and_then(|animation| animation.frames.get(index));
    match frame {
        Some((image, duration)) => AnimationFrame {
            rgba: image.as_raw().as_ptr(),
            width: image.width() as u32,
            height: image.height() as u32,
            milliseconds: duration.as_millis() as u32,
        },
        None => AnimationFrame { rgba: std::ptr::null(), width: 0, height: 0, milliseconds: 0 },
    }
}

/// # Safety
/// `animation` comes from [`whatslight_animation_open`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn whatslight_animation_close(animation: *mut Animation) {
    if !animation.is_null() {
        drop(unsafe { Box::from_raw(animation) });
    }
}
