//! Sharing the screen or a window in a call.
//!
//! The desktop asks which one and hands over a PipeWire stream (`org.freedesktop.portal.ScreenCast`), so WhatsLight
//! only ever sees what was chosen. In a call the picture takes the place of the camera: [`crate::camera::Source`] opens
//! it under the name [`DEVICE`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Cursor;
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::spa;
use pw::spa::param::format::{FormatProperties, MediaSubtype, MediaType};
use pw::spa::param::video::{VideoFormat, VideoInfoRaw};
use pw::spa::param::{ParamType, format_utils};
use pw::spa::pod::Pod;
use pw::spa::utils::{Direction, Fraction, Rectangle, SpaTypes};
use zbus::export::ordered_stream::OrderedStreamExt;
use zbus::{ObjectPath, OwnedObjectPath, OwnedVariant, Variant};

use crate::camera::I420;

/// What a call names instead of a camera
pub const DEVICE: &str = "screen";
/// Text stays readable at this rate, and most of a screen stands still anyway
pub const RATE: u32 = 15;
/// So long until the first picture has to be here
const PATIENCE: Duration = Duration::from_secs(5);

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const CASTS: &str = "org.freedesktop.portal.ScreenCast";

/// What somebody agreed to show. The session ends with its connection.
struct Shared {
    session: Session,
    stream: OwnedFd,
    node: u32,
}

#[derive(Clone)]
pub struct Session {
    connection: zbus::Connection,
    path: OwnedObjectPath,
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

type Answer = HashMap<String, OwnedVariant>;

/// Every question to the portal is answered by a signal on an object of its own.
async fn request(
    connection: &zbus::Connection,
    portal: &zbus::Proxy<'_>,
    method: &str,
    session: Option<&ObjectPath<'_>>,
    parent: Option<&str>,
    mut options: HashMap<&str, Variant<'_>>,
) -> Result<Answer, String> {
    let text = |error: zbus::Error| error.to_string();
    let token = format!("whatslight{:08x}", rand::random::<u32>());
    let name = connection.unique_name().map(|name| name.trim_start_matches(':').replace('.', "_")).unwrap_or_default();
    let path = format!("{PATH}/request/{name}/{token}");
    options.insert("handle_token", Variant::from(token));
    let answer = zbus::Proxy::new(connection, PORTAL, path, "org.freedesktop.portal.Request").await.map_err(text)?;
    let mut answers = answer.receive_signal("Response").await.map_err(text)?;
    match (session, parent) {
        (Some(session), Some(parent)) => portal.call_method(method, &(session, parent, options)).await,
        (Some(session), None) => portal.call_method(method, &(session, options)).await,
        _ => portal.call_method(method, &(options,)).await,
    }
    .map_err(text)?;
    let message = answers.next().await.ok_or("the desktop did not answer")?;
    let (code, values): (u32, Answer) = message.body().deserialize().map_err(text)?;
    if code == 0 { Ok(values) } else { Err(String::new()) }
}

/// Asks which screen or window to show. An empty error means nobody chose one.
pub async fn choose() -> Result<Session, String> {
    let text = |error: zbus::Error| error.to_string();
    let connection = zbus::Connection::session().await.map_err(text)?;
    let portal = zbus::Proxy::new(&connection, PORTAL, PATH, CASTS).await.map_err(text)?;
    let token = format!("whatslight{:08x}", rand::random::<u32>());
    let options = HashMap::from([("session_handle_token", Variant::from(token))]);
    let created = request(&connection, &portal, "CreateSession", None, None, options).await?;
    let path = created
        .get("session_handle")
        .and_then(|value| <&str>::try_from(value).ok())
        .and_then(|path| OwnedObjectPath::try_from(path).ok())
        .ok_or("the desktop started no session")?;

    // A screen or a window, one of them, with the pointer painted into the picture
    let options =
        HashMap::from([("types", Variant::from(3_u32)), ("multiple", Variant::from(false)), ("cursor_mode", Variant::from(2_u32))]);
    request(&connection, &portal, "SelectSources", Some(&path), None, options).await?;
    let started = request(&connection, &portal, "Start", Some(&path), Some(""), HashMap::new()).await?;
    let node = started
        .get("streams")
        .and_then(|streams| streams.try_clone().ok())
        .and_then(|streams| Vec::<(u32, HashMap<String, OwnedVariant>)>::try_from(streams).ok())
        .and_then(|streams| streams.first().map(|(node, _)| *node))
        .ok_or("the desktop shared nothing")?;
    let options: HashMap<&str, Variant<'_>> = HashMap::new();
    let stream: zbus::OwnedFd =
        portal.call("OpenPipeWireRemote", &(&path, options)).await.map_err(|error: zbus::Error| error.to_string())?;
    let session = Session { connection, path };
    *SHARED.lock().unwrap_or_else(PoisonError::into_inner) =
        Some(Shared { session: session.clone(), stream: stream.into(), node });
    Ok(session)
}

impl Session {
    /// Returns when the desktop ended it, for example because somebody clicked "Stop sharing" in the panel.
    pub async fn ended(&self) {
        let proxy = zbus::Proxy::new(&self.connection, PORTAL, &self.path, "org.freedesktop.portal.Session").await;
        if let Ok(proxy) = proxy
            && let Ok(mut signals) = proxy.receive_signal("Closed").await
        {
            signals.next().await;
        }
    }
}

/// Lets go of what is shown.
pub async fn stop() {
    let shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(Shared { session, .. }) = shared {
        let end = "org.freedesktop.portal.Session";
        let _ = session.connection.call_method(Some(PORTAL), &session.path, Some(end), "Close", &()).await;
    }
}

/// What the stream delivered last.
#[derive(Default)]
struct Latest {
    format: Option<(VideoFormat, usize, usize)>,
    /// Counts the pictures
    number: u64,
    /// The newest one as it came: bytes in a line, width, height, red before blue
    raw: Vec<u8>,
    shape: (usize, usize, usize, bool),
    failed: Option<String>,
}

/// An open stream. It is made, read and dropped on one thread.
pub struct Screen {
    latest: Rc<RefCell<Latest>>,
    picture: Option<I420>,
    seen: u64,
    next: Instant,
    // In this order: the listener has to go before what it listens to
    _listener: pw::stream::StreamListener<()>,
    _stream: pw::stream::StreamRc,
    _core: pw::core::CoreRc,
    _context: pw::context::ContextRc,
    main_loop: pw::main_loop::MainLoopRc,
}

/// What can be read. With `calm` only as many pictures come as are sent, screens with 144 pictures a second included.
fn formats(calm: bool) -> Result<Vec<u8>, String> {
    let mut object = spa::pod::object!(
        SpaTypes::ObjectParamFormat,
        ParamType::EnumFormat,
        spa::pod::property!(FormatProperties::MediaType, Id, MediaType::Video),
        spa::pod::property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        spa::pod::property!(
            FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRx,
            VideoFormat::BGRx,
            VideoFormat::BGRA,
            VideoFormat::RGBx,
            VideoFormat::RGBA
        ),
        spa::pod::property!(
            FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            Rectangle { width: 1920, height: 1080 },
            Rectangle { width: 1, height: 1 },
            Rectangle { width: 16384, height: 16384 }
        ),
        spa::pod::property!(
            FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: RATE, denom: 1 },
            Fraction { num: 0, denom: 1 },
            Fraction { num: 60, denom: 1 }
        ),
    );
    if calm {
        object.properties.push(spa::pod::property!(
            FormatProperties::VideoMaxFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: RATE, denom: 1 },
            Fraction { num: 0, denom: 1 },
            Fraction { num: RATE, denom: 1 }
        ));
    }
    spa::pod::serialize::PodSerializer::serialize(Cursor::new(Vec::new()), &spa::pod::Value::Object(object))
        .map(|(bytes, _)| bytes.into_inner())
        .map_err(|error| error.to_string())
}

impl Screen {
    /// Opens what [`choose`] got.
    pub fn open() -> Result<Self, String> {
        let (stream, node) = {
            let shared = SHARED.lock().unwrap_or_else(PoisonError::into_inner);
            let shared = shared.as_ref().ok_or("nothing is shared")?;
            (shared.stream.try_clone().map_err(|error| error.to_string())?, shared.node)
        };
        Self::of(Some(stream), node)
    }

    fn of(connection: Option<OwnedFd>, node: u32) -> Result<Self, String> {
        let text = |error: pw::Error| error.to_string();
        pw::init();
        let main_loop = pw::main_loop::MainLoopRc::new(None).map_err(text)?;
        let context = pw::context::ContextRc::new(&main_loop, None).map_err(text)?;
        let core = match connection {
            Some(connection) => context.connect_fd_rc(connection, None),
            None => context.connect_rc(None),
        }
        .map_err(text)?;
        let properties = pw::properties::properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        };
        let stream = pw::stream::StreamRc::new(core.clone(), "WhatsLight", properties).map_err(text)?;
        let latest = Rc::new(RefCell::new(Latest::default()));
        let (state, format, picture) = (latest.clone(), latest.clone(), latest.clone());
        let listener = stream
            .add_local_listener::<()>()
            .state_changed(move |_, (), _, new| {
                if let pw::stream::StreamState::Error(error) = &new {
                    state.borrow_mut().failed = Some(error.clone());
                } else if matches!(new, pw::stream::StreamState::Unconnected) {
                    state.borrow_mut().failed = Some("the picture ended".into());
                }
            })
            .param_changed(move |_, (), id, param| {
                let Some(param) = param.filter(|_| id == ParamType::Format.as_raw()) else { return };
                let raw = matches!(format_utils::parse_format(param), Ok((MediaType::Video, MediaSubtype::Raw)));
                let mut info = VideoInfoRaw::new();
                if raw && info.parse(param).is_ok() {
                    let size = info.size();
                    format.borrow_mut().format = Some((info.format(), size.width as usize, size.height as usize));
                }
            })
            .process(move |stream, ()| {
                // Only the newest one counts
                let mut buffer = None;
                while let Some(next) = stream.dequeue_buffer() {
                    buffer = Some(next);
                }
                let mut latest = picture.borrow_mut();
                if let Some((format, width, height)) = latest.format
                    && let Some(data) = buffer.as_mut().and_then(|buffer| buffer.datas_mut().first_mut())
                {
                    let (offset, stride) = (data.chunk().offset() as usize, data.chunk().stride().max(0) as usize);
                    let red_first = matches!(format, VideoFormat::RGBx | VideoFormat::RGBA);
                    let stride = if stride == 0 { width * 4 } else { stride };
                    if data.chunk().size() > 0
                        && let Some(bytes) = data.data().and_then(|bytes| bytes.get(offset..))
                        && let Some(bytes) = bytes.get(..stride * (height.max(1) - 1) + width * 4)
                    {
                        latest.raw.clear();
                        latest.raw.extend_from_slice(bytes);
                        latest.shape = (stride, width, height, red_first);
                        latest.number += 1;
                    }
                }
            })
            .register()
            .map_err(text)?;
        let (calm, any) = (formats(true)?, formats(false)?);
        let mut parameters = [Pod::from_bytes(&calm).ok_or("no format")?, Pod::from_bytes(&any).ok_or("no format")?];
        let flags = pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS;
        stream.connect(Direction::Input, Some(node), flags, &mut parameters).map_err(text)?;

        let mut screen = Self {
            latest,
            picture: None,
            seen: 0,
            next: Instant::now(),
            _listener: listener,
            _stream: stream,
            _core: core,
            _context: context,
            main_loop,
        };
        let until = Instant::now() + PATIENCE;
        while !screen.convert() {
            if let Some(error) = screen.latest.borrow_mut().failed.take() {
                return Err(error);
            }
            if Instant::now() > until {
                return Err("no picture came".into());
            }
            screen.wait(Duration::from_millis(50));
        }
        Ok(screen)
    }

    fn wait(&self, time: Duration) {
        self.main_loop.loop_().iterate(pw::loop_::Timeout::Finite(time));
    }

    pub fn size(&self) -> (usize, usize) {
        self.picture.as_ref().map_or((1280, 720), |picture| (picture.width, picture.height))
    }

    /// Turns the newest picture into what is sent. Pictures nobody reads cost no more than their copy.
    fn convert(&mut self) -> bool {
        let latest = self.latest.borrow();
        if latest.number != self.seen {
            self.seen = latest.number;
            let (stride, width, height, red_first) = latest.shape;
            if let Some(picture) = to_i420(&latest.raw, stride, (width, height), red_first) {
                self.picture = Some(picture);
            }
        }
        self.picture.is_some()
    }

    /// The picture on the screen now, at a steady rate. What stands still sends no new pictures, so the last one is
    /// given again: somebody who joins late has to see it too.
    pub fn read<R>(&mut self, convert: impl FnOnce(&I420) -> R) -> Result<R, String> {
        loop {
            let now = Instant::now();
            if now >= self.next {
                break;
            }
            self.wait((self.next - now).max(Duration::from_millis(1)));
        }
        // Takes what is waiting without sleeping
        self.wait(Duration::ZERO);
        // From the time it was due, or every picture would come a little later than the one before
        let step = Duration::from_secs(1) / RATE;
        let now = Instant::now();
        self.next = if now > self.next + step { now } else { self.next } + step;
        if let Some(error) = self.latest.borrow_mut().failed.take() {
            return Err(error);
        }
        self.convert();
        self.picture.as_ref().map(convert).ok_or_else(|| "no picture".into())
    }
}

/// Four bytes per point to YUV 4:2:0, BT.601 with a limited range like the camera's.
fn to_i420(bytes: &[u8], stride: usize, (width, height): (usize, usize), red_first: bool) -> Option<I420> {
    let (width, height) = (width & !1, height & !1);
    let stride = if stride == 0 { width * 4 } else { stride };
    if width == 0 || height == 0 || bytes.len() < stride * (height - 1) + width * 4 {
        return None;
    }
    let (r, b) = if red_first { (0, 2) } else { (2, 0) };
    let mut y = vec![0; width * height];
    let mut u = vec![0; width * height / 4];
    let mut v = vec![0; width * height / 4];
    for row in 0..height / 2 {
        let lines = [&bytes[2 * row * stride..][..width * 4], &bytes[(2 * row + 1) * stride..][..width * 4]];
        for (at, line) in lines.iter().enumerate() {
            let target = &mut y[(2 * row + at) * width..][..width];
            for (value, point) in target.iter_mut().zip(line.chunks_exact(4)) {
                let sum = 66 * u32::from(point[r]) + 129 * u32::from(point[1]) + 25 * u32::from(point[b]);
                *value = ((sum + 128) >> 8) as u8 + 16;
            }
        }
        for column in 0..width / 2 {
            let sum = |channel: usize| -> i32 {
                lines.iter().map(|line| i32::from(line[column * 8 + channel]) + i32::from(line[column * 8 + 4 + channel])).sum()
            };
            let (red, green, blue) = (sum(r), sum(1), sum(b));
            let place = row * width / 2 + column;
            u[place] = (((-38 * red - 74 * green + 112 * blue + 512) >> 10) + 128) as u8;
            v[place] = (((112 * red - 94 * green - 18 * blue + 512) >> 10) + 128) as u8;
        }
    }
    Some(I420 { width, height, y, u, v })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_keep_their_place() {
        // Left half red, right half blue, one point of padding on every line
        let line: Vec<u8> = [[0, 0, 255, 0], [0, 0, 255, 0], [255, 0, 0, 0], [255, 0, 0, 0], [9, 9, 9, 9]].concat();
        let picture = to_i420(&line.repeat(2), 20, (4, 2), false).unwrap();
        assert_eq!((picture.width, picture.height, picture.y.len(), picture.u.len()), (4, 2, 8, 2));
        assert_eq!((picture.y[0], picture.u[0], picture.v[0]), (82, 90, 240));
        assert_eq!((picture.y[2], picture.u[1], picture.v[1]), (41, 240, 110));
        let turned = to_i420(&line.repeat(2), 20, (4, 2), true).unwrap();
        assert_eq!((turned.u[0], turned.v[0]), (240, 110));
    }

    #[test]
    fn a_short_buffer_is_no_picture() {
        assert!(to_i420(&[0; 30], 16, (4, 2), false).is_none());
        assert!(to_i420(&[], 0, (0, 0), false).is_none());
        assert!(to_i420(&[0; 32], 0, (4, 2), false).is_some());
    }

    /// Needs a PipeWire server and a node with a picture: `WHATSLIGHT_TEST_NODE=…`, see `tools/screen.sh`.
    #[test]
    #[ignore = "needs a running PipeWire stream"]
    fn a_stream_delivers_pictures() {
        let node = std::env::var("WHATSLIGHT_TEST_NODE").unwrap().parse().unwrap();
        let mut screen = Screen::of(None, node).unwrap();
        let (width, height) = screen.size();
        let started = Instant::now();
        for _ in 0..15 {
            screen.read(|picture| assert!(picture.y.iter().any(|value| *value > 60))).unwrap();
        }
        println!("{width}x{height}, 15 pictures in {:?}", started.elapsed());
        assert!((800..1500).contains(&started.elapsed().as_millis()), "{:?}", started.elapsed());
    }

    /// The same, but the desktop is asked for it. `tools/test-portal.py` answers in its place.
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs a desktop that lets somebody choose"]
    async fn the_desktop_shares_a_screen() {
        choose().await.unwrap();
        tokio::task::spawn_blocking(|| {
            let mut screen = Screen::open().unwrap();
            assert_eq!(screen.size(), (1600, 900));
            screen.read(|picture| assert!(picture.y.iter().any(|value| *value > 60))).unwrap();
        })
        .await
        .unwrap();
        stop().await;
        assert!(Screen::open().is_err());
    }
}
