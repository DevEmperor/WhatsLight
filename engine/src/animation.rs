//! Frames of WhatsApp GIFs, animated WebP and Lottie stickers, and posters of downloaded media.
//!
//! Photos, GIFs, and H.264 MP4 decode in-process; other MP4 codecs use
//! `ffmpeg` when available.

use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use egui::ColorImage;

use crate::tools;

/// Maximum frame width uploaded to the GPU.
const MAX_WIDTH: u32 = 320;
/// Maximum frames kept per animation.
const MAX_FRAMES: usize = 150;
/// Bound source pixels before either poster decoder allocates its full canvas.
const MAX_IMAGE_SIDE: u32 = 4096;
/// Encoded sources and each image decoder use at most this allocation allowance.
const MAX_IMAGE_BYTES: u64 = 64 * 1024 * 1024;

/// The frames of a file, each with the time it stays on screen.
pub struct Decoded {
    pub frames: Vec<(ColorImage, Duration)>,
}

/// Decodes the picture shown while nothing plays, for a photo as well. It blocks, so call it off the interface thread.
pub fn first_frame(path: &Path) -> Option<ColorImage> {
    decode(path, 1)?.frames.into_iter().next().map(|(image, _)| image)
}

/// Decodes every frame that is kept, or nothing for a WebP that does not move. It blocks as well.
pub fn frames(path: &Path) -> Option<Decoded> {
    decode(path, MAX_FRAMES)
}

/// MP4 playback is always available because H.264 decodes in-process.
/// Whether a WebP file's header announces an animation, without decoding it.
/// The format requires an animated file to start with a VP8X chunk whose
/// flags carry the animation bit; the ANIM chunk itself can come after a
/// colour profile, far from the start.
pub fn webp_moves(head: &[u8]) -> bool {
    if head.len() < 12 || &head[0..4] != b"RIFF" || &head[8..12] != b"WEBP" {
        return false;
    }
    let flagged = head.len() >= 21 && &head[12..16] == b"VP8X" && head[20] & 0x02 != 0;
    flagged
        || head[..head.len().min(64)]
            .windows(4)
            .any(|window| window == b"ANIM")
}

pub fn can_play_video() -> bool {
    true
}

/// Whether `ffmpeg` is available for other MP4 codecs.
fn ffmpeg_present() -> bool {
    static KNOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *KNOWN.get_or_init(|| {
        tools::command("ffmpeg")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    })
}

/// Decodes up to `limit` frames.
fn decode(path: &Path, limit: usize) -> Option<Decoded> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "jpg" | "jpeg" | "png" => decode_still(path),
        "webp" if limit == 1 => {
            decode_image(path, &extension, limit).or_else(|| decode_still(path))
        }
        "webp" | "gif" => decode_image(path, &extension, limit),
        "was" => crate::lottie::decode(path, limit).map(|frames| Decoded { frames }),
        _ => decode_video(path, limit),
    }
}

/// Strict source dimensions plus a decoder allocation allowance, applied before decoding.
fn image_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_SIDE);
    limits.max_image_height = Some(MAX_IMAGE_SIDE);
    limits.max_alloc = Some(MAX_IMAGE_BYTES);
    limits
}

/// Read a bounded encoded source even if its file grows while it is being read.
fn image_source(path: &Path) -> Option<Vec<u8>> {
    let file = std::fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > MAX_IMAGE_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_IMAGE_BYTES + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= MAX_IMAGE_BYTES).then_some(bytes)
}

/// Header parsing enforces dimensions before the image or WebP canvas is allocated.
fn image_reader(bytes: &[u8]) -> Option<image::ImageReader<std::io::Cursor<&[u8]>>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    reader.limits(image_limits());
    Some(reader)
}

/// A downloaded photo's small poster, built on the decoder thread, never the UI thread.
fn decode_still(path: &Path) -> Option<Decoded> {
    use image::ImageDecoder;
    let bytes = image_source(path)?;
    let mut decoder = image_reader(&bytes)?.into_decoder().ok()?;
    let orientation = decoder.orientation().ok()?;
    let mut limits = image_limits();
    limits.reserve(decoder.total_bytes()).ok()?;
    decoder.set_limits(limits).ok()?;
    let mut image = image::DynamicImage::from_decoder(decoder).ok()?;
    if image.width() > MAX_WIDTH || image.height() > MAX_WIDTH {
        image = image.thumbnail(MAX_WIDTH, MAX_WIDTH);
    }
    image.apply_orientation(orientation);
    let image = image.to_rgba8();
    Some(Decoded {
        frames: vec![(to_color_image(&image), Duration::ZERO)],
    })
}

/// Decodes animated GIF with the `image` crate.
fn decode_image(path: &Path, extension: &str, limit: usize) -> Option<Decoded> {
    if extension != "gif" {
        return decode_webp(path, limit);
    }
    decode_gif(&image_source(path)?, limit)
}

/// Decodes animated GIF within the same limits as stills and WebP. The
/// `image` crate's GIF decoder starts without limits, and its frames are
/// composited on a canvas of the size the file declares, so a file of a few
/// bytes could ask for gigabytes before a single pixel was read.
fn decode_gif(bytes: &[u8], limit: usize) -> Option<Decoded> {
    use image::{AnimationDecoder, ImageDecoder};
    let mut decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    decoder.set_limits(image_limits()).ok()?;
    let mut decoded = Vec::new();
    for frame in decoder.into_frames().take(limit) {
        let frame = frame.ok()?;
        let (numerator, denominator) = frame.delay().numer_denom_ms();
        let delay = Duration::from_millis(u64::from(numerator / denominator.max(1)).max(20));
        let image = frame.into_buffer();
        // A poster fits both sides, as an animated WebP's does.
        let image = if limit == 1 && (image.width() > MAX_WIDTH || image.height() > MAX_WIDTH) {
            image::DynamicImage::ImageRgba8(image)
                .thumbnail(MAX_WIDTH, MAX_WIDTH)
                .to_rgba8()
        } else {
            image
        };
        decoded.push((to_color_image(&image), delay));
    }
    Some(Decoded { frames: decoded })
}

/// Decodes animated WebP with libwebp. It returns complete canvas frames,
/// unlike the `image` decoder, which did not apply frame disposal correctly.
fn decode_webp(path: &Path, limit: usize) -> Option<Decoded> {
    let bytes = image_source(path)?;
    let announced = webp_moves(&bytes);
    // libwebp allocates its canvas in Decoder::new, so inspect with the
    // dimension-limited header reader first, including for animated files.
    image_reader(&bytes)?.into_dimensions().ok()?;
    let decoder = webp_animation::Decoder::new(&bytes).ok()?;
    let (width, height) = decoder.dimensions();
    let mut decoded = Vec::new();
    let mut previous = 0i64;
    // A second frame tells an animation from a still, even for a poster.
    for frame in decoder.into_iter().take(limit.max(2)) {
        let image = image::RgbaImage::from_raw(width, height, frame.data().to_vec())?;
        let delay = (i64::from(frame.timestamp()) - previous).max(20) as u64;
        previous = i64::from(frame.timestamp());
        let image = if limit == 1 && (width > MAX_WIDTH || height > MAX_WIDTH) {
            image::DynamicImage::ImageRgba8(image)
                .thumbnail(MAX_WIDTH, MAX_WIDTH)
                .to_rgba8()
        } else {
            image
        };
        decoded.push((to_color_image(&image), Duration::from_millis(delay)));
    }
    // A single frame is a still for the static-image path, unless the file
    // announces an animation: callers draw such a file only through this
    // path, so its one frame shows here.
    if decoded.is_empty() || (decoded.len() < 2 && !announced) {
        return None;
    }
    decoded.truncate(limit);
    Some(Decoded { frames: decoded })
}

fn to_color_image(image: &image::RgbaImage) -> ColorImage {
    let image = if image.width() > MAX_WIDTH {
        let height = (image.height() * MAX_WIDTH / image.width()).max(1);
        image::imageops::resize(
            image,
            MAX_WIDTH,
            height,
            image::imageops::FilterType::Triangle,
        )
    } else {
        image.clone()
    };
    ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    )
}

/// Decodes MP4 to scaled RGBA frames with `ffmpeg`.
fn decode_video(path: &Path, limit: usize) -> Option<Decoded> {
    // Decode WhatsApp's H.264 MP4s in-process and use ffmpeg for other codecs.
    decode_mp4(path, limit).or_else(|| decode_with_ffmpeg(path, limit))
}

/// The demuxer `ffmpeg` and `ffprobe` must read a file with, or `None` for
/// a file they are not given. The extension comes from the sender, so the
/// format is pinned rather than probed: a probed `.m3u8` playlist or `.sdp`
/// would have ffmpeg fetch addresses from the network, past the proxy.
fn ffmpeg_format(path: &Path) -> Option<&'static str> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        // The cache names a file without its own name by its MIME subtype,
        // so `video/quicktime`, `video/x-m4v` and `video/x-matroska` arrive
        // under those, and one sent as `video/3GPP` under `3gpp`.
        "mp4" | "m4v" | "mov" | "3gp" | "3gpp" | "quicktime" | "x-m4v" => Some("mov"),
        "webm" | "mkv" | "x-matroska" => Some("matroska"),
        _ => None,
    }
}

/// The size a video shows at, from ffprobe's `key=value` lines: its stored
/// width and height, swapped when it is turned a quarter turn. ffmpeg turns
/// the frames upright before `scale`, so sizing them from the stored axes
/// stretched a portrait video into landscape.
fn displayed_size(probe: &str) -> Option<(u32, u32)> {
    let (mut width, mut height, mut rotation, mut tag) = (None, None, None, None);
    for line in probe.lines() {
        let Some((key, value)) = line.trim().split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key {
            "width" => width = value.parse::<u32>().ok(),
            "height" => height = value.parse::<u32>().ok(),
            // The display matrix's angle, else the older `rotate` tag.
            "rotation" => rotation = value.parse::<f64>().ok(),
            "TAG:rotate" => tag = value.parse::<f64>().ok(),
            _ => {}
        }
    }
    let (width, height) = (width.filter(|&w| w > 0)?, height.filter(|&h| h > 0)?);
    let quarter_turns = (rotation.or(tag).unwrap_or(0.0) / 90.0).round();
    if quarter_turns.is_finite() && quarter_turns % 2.0 != 0.0 {
        Some((height, width))
    } else {
        Some((width, height))
    }
}

/// The size ffmpeg scales a `width` x `height` video to: at most
/// [`MAX_WIDTH`] wide and [`MAX_IMAGE_SIDE`] tall, as decoded WebP and GIF
/// frames are, keeping the aspect ratio, with an even height.
fn ffmpeg_size(width: u32, height: u32) -> (u32, u32) {
    let (width, height) = (u64::from(width.max(1)), u64::from(height.max(1)));
    // Scale by the tighter of the two limits, never up.
    let (numerator, denominator) =
        if u64::from(MAX_WIDTH) * height <= u64::from(MAX_IMAGE_SIDE) * width {
            (u64::from(MAX_WIDTH).min(width), width)
        } else {
            (u64::from(MAX_IMAGE_SIDE).min(height), height)
        };
    let out_width = (width * numerator / denominator).clamp(1, u64::from(MAX_WIDTH)) as u32;
    let out_height =
        ((height * numerator / denominator).clamp(2, u64::from(MAX_IMAGE_SIDE)) as u32) & !1;
    (out_width, out_height)
}

/// Decodes an MP4 video track in-process.
fn decode_mp4(path: &Path, limit: usize) -> Option<Decoded> {
    let file = std::fs::File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    decode_mp4_from(std::io::BufReader::new(file), size, limit)
}

/// Decodes the video track of an MP4 of `size` bytes read from `reader`.
fn decode_mp4_from<R: std::io::Read + std::io::Seek>(
    reader: R,
    size: u64,
    limit: usize,
) -> Option<Decoded> {
    let mut mp4 = mp4::Mp4Reader::read_header(reader, size).ok()?;
    let (track_id, timescale, shift, end, sps, pps, count) = {
        let track = mp4
            .tracks()
            .values()
            .find(|track| track.track_type().ok() == Some(mp4::TrackType::Video))?;
        (
            track.track_id(),
            u64::from(track.timescale().max(1)),
            edit_shift(track) as i64,
            track.duration(),
            track.sequence_parameter_set().ok()?.to_vec(),
            track.picture_parameter_set().ok()?.to_vec(),
            track.sample_count(),
        )
    };
    let end = (end.as_nanos() * u128::from(timescale) / 1_000_000_000) as i64;
    // Flushing after every packet, the default, breaks streams with
    // B-frames: the decoder then gives up at the first one. Reordered frames
    // come out on their own and the rest with `flush_remaining`.
    let mut decoder = openh264::decoder::Decoder::with_api_config(
        openh264::OpenH264API::from_source(),
        openh264::decoder::DecoderConfig::new()
            .flush_after_decode(openh264::decoder::Flush::NoFlush),
    )
    .ok()?;
    let mut images = Vec::new();
    // Presentation times of the samples fed. H.264 returns frames in display
    // order, so sorting these lines them up with the images.
    let mut times: Vec<i64> = Vec::new();
    // Send parameter sets and samples to the decoder in Annex B format.
    let mut parameters = Vec::new();
    push_annex_b(&mut parameters, &sps);
    push_annex_b(&mut parameters, &pps);
    let _ = decoder.decode(&parameters);
    let mut truncated = false;
    for sample_id in 1..=count {
        if images.len() >= limit {
            truncated = true;
            break;
        }
        let Ok(Some(sample)) = mp4.read_sample(track_id, sample_id) else {
            break;
        };
        times.push(sample.start_time as i64 + i64::from(sample.rendering_offset));
        let mut annex_b = Vec::with_capacity(sample.bytes.len() + 16);
        avcc_to_annex_b(&mut annex_b, &sample.bytes);
        if let Ok(Some(yuv)) = decoder.decode(&annex_b)
            && let Some(image) = frame_of(&yuv)
        {
            images.push(image);
        }
    }
    if let Ok(rest) = decoder.flush_remaining() {
        for yuv in &rest {
            if images.len() >= limit {
                truncated = true;
                break;
            }
            if let Some(image) = frame_of(yuv) {
                images.push(image);
            }
        }
    }
    if images.is_empty() {
        return None;
    }
    times.sort_unstable();
    let delay = |ticks: i64| {
        Duration::from_millis(
            (u64::try_from(ticks.max(0)).unwrap_or(0) * 1000 / timescale).clamp(20, 1000),
        )
    };
    let mut frames = Vec::with_capacity(images.len());
    for (index, image) in images.into_iter().enumerate() {
        let delay = if let Some(next) = times.get(index + 1) {
            delay(next - times[index])
        } else if truncated {
            frames
                .last()
                .map_or(Duration::from_millis(20), |(_, delay)| *delay)
        } else {
            delay(end - (times[index] - shift))
        };
        frames.push((image, delay));
    }
    Some(Decoded { frames })
}

/// What an MP4 says about itself, with a picture from its start: what the
/// message sending it carries, so it shows as a video before it is downloaded.
pub(crate) struct Poster {
    /// A frame about a second in (openings are often black), scaled down.
    /// `None` when the codec is not one decoded in-process.
    pub picture: Option<image::RgbImage>,
    pub width: u32,
    pub height: u32,
    pub seconds: u32,
}

/// Reads the size, length, and a poster frame of the MP4 in `bytes`.
pub(crate) fn poster(bytes: &[u8]) -> Option<Poster> {
    poster_from(|| Some(std::io::Cursor::new(bytes)), bytes.len() as u64)
}

/// A small JPEG of the video at `path` with the size of the video and its length in seconds.
pub fn preview(path: &Path) -> Option<(Option<Vec<u8>>, (u32, u32), u32)> {
    let poster = poster_of(path)?;
    let picture = poster.picture.and_then(|picture| {
        let mut jpeg = Vec::new();
        let small = image::DynamicImage::ImageRgb8(picture).thumbnail(96, 96);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 60).encode_image(&small).ok()?;
        Some(jpeg)
    });
    Some((picture, (poster.width, poster.height), poster.seconds))
}

/// The same for a file that is too large to hold in memory.
pub(crate) fn poster_of(path: &Path) -> Option<Poster> {
    let size = std::fs::metadata(path).ok()?.len();
    poster_from(|| std::fs::File::open(path).ok().map(std::io::BufReader::new), size)
}

/// A picture out of the video at `path` that is sharp enough to stand for it, at most `side` pixels long. It comes from
/// about a second in, as openings are often black. It blocks.
pub fn video_still(path: &Path, side: u32) -> Option<image::RgbaImage> {
    let size = std::fs::metadata(path).ok()?.len();
    let open = || std::fs::File::open(path).ok().map(std::io::BufReader::new);
    let second = |at: f32| still_at(open()?, size, at);
    let first = second(1.0);
    let image = match first {
        // One that starts with a longer fade
        Some(image) if dark(&image) => second(5.0).filter(|later| !dark(later)).or(Some(image)),
        Some(image) => Some(image),
        None => ffmpeg_still(path, side),
    }?;
    Some(no_longer_than(image, side))
}

/// The same from the first bytes of an MP4, as far as they go. Nothing if it does not begin with its index, or if there
/// is only black.
pub(crate) fn still_of_start(bytes: &[u8], side: u32) -> Option<image::RgbaImage> {
    let image = still_at(std::io::Cursor::new(bytes), index_end(bytes)?, 1.0)?;
    (!dark(&image)).then(|| no_longer_than(image, side))
}

/// Where the index of an MP4 ends, if all of it is there.
fn index_end(bytes: &[u8]) -> Option<u64> {
    let mut at = 0usize;
    loop {
        let head = bytes.get(at..at.checked_add(8)?)?;
        let size = u32::from_be_bytes(head[..4].try_into().ok()?) as usize;
        let end = at.checked_add(size)?;
        if size < 8 || end > bytes.len() {
            return None;
        }
        if &head[4..] == b"moov" {
            return Some(end as u64);
        }
        at = end;
    }
}

fn dark(image: &image::RgbaImage) -> bool {
    let bright = image.pixels().step_by(37).filter(|pixel| pixel.0[..3].iter().any(|&value| value > 40)).count();
    bright * 50 < image.pixels().len() / 37
}

fn no_longer_than(image: image::RgbaImage, side: u32) -> image::RgbaImage {
    if image.width().max(image.height()) <= side {
        return image;
    }
    image::DynamicImage::ImageRgba8(image).resize(side, side, image::imageops::FilterType::Triangle).to_rgba8()
}

/// The frame `seconds` into an H.264 MP4 in its full size, or the last one before it that can be read.
fn still_at<R: std::io::Read + std::io::Seek>(reader: R, size: u64, seconds: f32) -> Option<image::RgbaImage> {
    let mut mp4 = mp4::Mp4Reader::read_header(reader, size).ok()?;
    let (track_id, turns, sps, pps, from, to) = {
        let track = mp4
            .tracks()
            .values()
            .find(|track| track.track_type().ok() == Some(mp4::TrackType::Video))?;
        let to = ((track.frame_rate() as f32 * seconds).round() as u32).clamp(1, track.sample_count().max(1));
        // Decoding starts at a frame that needs no other
        let from = match &track.trak.mdia.minf.stbl.stss {
            Some(whole) => whole.entries.iter().copied().filter(|&sample| sample <= to).max().unwrap_or(1),
            None => to,
        };
        (
            track.track_id(),
            quarter_turns(track),
            track.sequence_parameter_set().ok()?.to_vec(),
            track.picture_parameter_set().ok()?.to_vec(),
            from,
            to.min(from + 300),
        )
    };
    let mut decoder = openh264::decoder::Decoder::with_api_config(
        openh264::OpenH264API::from_source(),
        openh264::decoder::DecoderConfig::new().flush_after_decode(openh264::decoder::Flush::NoFlush),
    )
    .ok()?;
    let mut parameters = Vec::new();
    push_annex_b(&mut parameters, &sps);
    push_annex_b(&mut parameters, &pps);
    let _ = decoder.decode(&parameters);
    let mut image = None;
    for sample_id in from..=to {
        let Ok(Some(sample)) = mp4.read_sample(track_id, sample_id) else {
            break;
        };
        let mut annex_b = Vec::with_capacity(sample.bytes.len() + 16);
        avcc_to_annex_b(&mut annex_b, &sample.bytes);
        if let Ok(Some(yuv)) = decoder.decode(&annex_b) {
            image = whole_frame_of(&yuv).or(image);
        }
    }
    if image.is_none() {
        image = decoder.flush_remaining().ok()?.first().and_then(whole_frame_of);
    }
    image.map(|image| turned(image, turns))
}

/// How often the picture of a track is turned to the right by a quarter when it is shown. Phones film upright this way.
fn quarter_turns(track: &mp4::Mp4Track) -> u8 {
    let matrix = &track.trak.tkhd.matrix;
    match (matrix.a.signum(), matrix.b.signum(), matrix.c.signum(), matrix.d.signum()) {
        (0, 1, -1, 0) => 1,
        (-1, 0, 0, -1) => 2,
        (0, -1, 1, 0) => 3,
        _ => 0,
    }
}

fn turned<P: image::Pixel + 'static>(
    image: image::ImageBuffer<P, Vec<P::Subpixel>>,
    turns: u8,
) -> image::ImageBuffer<P, Vec<P::Subpixel>> {
    match turns {
        1 => image::imageops::rotate90(&image),
        2 => image::imageops::rotate180(&image),
        3 => image::imageops::rotate270(&image),
        _ => image,
    }
}

/// The same for the codecs that are not decoded in-process.
fn ffmpeg_still(path: &Path, side: u32) -> Option<image::RgbaImage> {
    let format = ffmpeg_format(path)?;
    if !ffmpeg_present() {
        return None;
    }
    // A shorter video has nothing after a second
    ["1", "0"].into_iter().find_map(|start| {
        let output = tools::command("ffmpeg")
            .args(["-v", "error", "-protocol_whitelist", "file", "-f", format, "-ss", start, "-i"])
            .arg(path)
            .args(["-an", "-frames:v", "1", "-vf"])
            .arg(format!("scale={side}:{side}:force_original_aspect_ratio=decrease"))
            .args(["-f", "image2pipe", "-c:v", "png", "pipe:1"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        image::load_from_memory_with_format(&output.stdout, image::ImageFormat::Png).ok().map(|image| image.to_rgba8())
    })
}

fn poster_from<R: std::io::Read + std::io::Seek>(open: impl Fn() -> Option<R>, size: u64) -> Option<Poster> {
    let mp4 = mp4::Mp4Reader::read_header(open()?, size).ok()?;
    let track = mp4
        .tracks()
        .values()
        .find(|track| track.track_type().ok() == Some(mp4::TrackType::Video))?;
    let turns = quarter_turns(track);
    let (width, height) = (u32::from(track.width()), u32::from(track.height()));
    let (width, height) = if turns % 2 == 1 { (height, width) } else { (width, height) };
    let seconds = mp4.duration().as_secs_f64().round() as u32;
    // A second in, within what a sixty-frame clip costs to decode.
    let frames = (track.frame_rate().round() as usize).clamp(1, 60);
    let picture = open()
        .and_then(|reader| decode_mp4_from(reader, size, frames))
        .and_then(|decoded| decoded.frames.into_iter().last())
        .and_then(|(frame, _)| {
            let [frame_width, frame_height] = frame.resolution();
            let rgb = frame
                .pixels()
                .iter()
                .flat_map(|pixel| {
                    let [r, g, b, _] = pixel.to_srgba_unmultiplied();
                    [r, g, b]
                })
                .collect();
            image::RgbImage::from_raw(frame_width as u32, frame_height as u32, rgb)
        })
        .map(|picture| turned(picture, turns));
    (width > 0 && height > 0).then_some(Poster {
        picture,
        width,
        height,
        seconds,
    })
}

/// Frame `index` of a video (or its last, if shorter), for demo posters.
#[cfg(any(test, feature = "demo"))]
pub(crate) fn video_frame(path: &Path, index: usize) -> Option<ColorImage> {
    decode_video(path, index + 1)?
        .frames
        .pop()
        .map(|(image, _)| image)
}

fn whole_frame_of(yuv: &openh264::decoder::DecodedYUV<'_>) -> Option<image::RgbaImage> {
    use openh264::formats::YUVSource;

    let (width, height) = yuv.dimensions();
    if width == 0 || height == 0 {
        return None;
    }
    let mut rgba = vec![0u8; width * height * 4];
    yuv.write_rgba8(&mut rgba);
    image::RgbaImage::from_raw(width as u32, height as u32, rgba)
}

/// Converts and scales one decoded frame.
fn frame_of(yuv: &openh264::decoder::DecodedYUV<'_>) -> Option<ColorImage> {
    let image = whole_frame_of(yuv)?;
    let (width, height) = image.dimensions();
    let out_width = width.min(MAX_WIDTH);
    let out_height = ((u64::from(height) * u64::from(out_width) / u64::from(width)) as u32).max(1);
    let scaled = if out_width == width {
        image
    } else {
        image::imageops::resize(
            &image,
            out_width,
            out_height,
            image::imageops::FilterType::Triangle,
        )
    };
    Some(to_color_image(&scaled))
}

/// Media time an MP4's edit list starts showing from, in track time units.
pub(crate) fn edit_shift(track: &mp4::Mp4Track) -> u64 {
    track
        .trak
        .edts
        .as_ref()
        .and_then(|edts| edts.elst.as_ref())
        .and_then(|elst| {
            // An empty edit, a delay before the track starts, has a
            // media time of -1.
            elst.entries
                .iter()
                .map(|entry| entry.media_time)
                .find(|&time| time != u64::from(u32::MAX) && time != u64::MAX)
        })
        .unwrap_or(0)
}

pub(crate) fn push_annex_b(out: &mut Vec<u8>, nal: &[u8]) {
    out.extend_from_slice(&[0, 0, 0, 1]);
    out.extend_from_slice(nal);
}

/// Converts length-prefixed AVCC NAL units to Annex B start codes.
pub(crate) fn avcc_to_annex_b(out: &mut Vec<u8>, sample: &[u8]) {
    let mut rest = sample;
    while rest.len() >= 4 {
        let length = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
        rest = &rest[4..];
        if length == 0 || length > rest.len() {
            break;
        }
        push_annex_b(out, &rest[..length]);
        rest = &rest[length..];
    }
}

fn decode_with_ffmpeg(path: &Path, limit: usize) -> Option<Decoded> {
    let format = ffmpeg_format(path)?;
    if !ffmpeg_present() {
        return None;
    }
    let probe = tools::command("ffprobe")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-f",
            format,
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height:stream_side_data=rotation:stream_tags=rotate",
            "-of",
            "default=noprint_wrappers=1",
        ])
        .arg(path)
        .output()
        .ok()?;
    let (width, height) = displayed_size(&String::from_utf8_lossy(&probe.stdout))?;
    let (out_width, out_height) = ffmpeg_size(width, height);
    let fps = 15u32;
    let mut child = tools::command("ffmpeg")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-f",
            format,
            "-i",
        ])
        .arg(path)
        .args([
            "-an",
            "-vf",
            &format!("fps={fps},scale={out_width}:{out_height}"),
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .stdin(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let frame_bytes = (out_width * out_height * 4) as usize;
    let mut frames = Vec::new();
    let delay = Duration::from_millis(1000 / u64::from(fps));
    let mut buffer = vec![0u8; frame_bytes];
    while frames.len() < limit {
        if stdout.read_exact(&mut buffer).is_err() {
            break;
        }
        frames.push((
            ColorImage::from_rgba_unmultiplied([out_width as usize, out_height as usize], &buffer),
            delay,
        ));
    }
    let _ = child.kill();
    let _ = child.wait();
    (!frames.is_empty()).then_some(Decoded { frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    use std::path::PathBuf;

    #[test]
    fn small_posters_keep_their_original_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        for extension in ["jpg", "png", "webp"] {
            let path = dir.path().join(format!("small.{extension}"));
            image::RgbImage::from_pixel(64, 48, image::Rgb([80, 120, 180]))
                .save(&path)
                .unwrap();
            assert_eq!(decode(&path, 1).unwrap().frames[0].0.resolution(), [64, 48]);
        }
        let path = dir.path().join("animated.webp");
        let mut encoder = webp_animation::Encoder::new((64, 48)).unwrap();
        for (index, shade) in [40, 200].into_iter().enumerate() {
            let frame = image::RgbaImage::from_pixel(64, 48, image::Rgba([shade, 0, 0, 255]));
            encoder.add_frame(&frame, index as i32 * 100).unwrap();
        }
        std::fs::write(&path, &*encoder.finalize(200).unwrap()).unwrap();
        assert_eq!(decode(&path, 1).unwrap().frames[0].0.resolution(), [64, 48]);
    }

    /// Tall animated posters stay bounded while playback retains its previous resolution.
    #[test]
    fn animated_webp_posters_bound_both_sides_without_shrinking_playback() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tall.webp");
        let mut encoder = webp_animation::Encoder::new((320, 4096)).unwrap();
        for (index, shade) in [40, 200].into_iter().enumerate() {
            let frame = image::RgbaImage::from_pixel(320, 4096, image::Rgba([shade, 0, 0, 255]));
            encoder.add_frame(&frame, index as i32 * 100).unwrap();
        }
        std::fs::write(&path, &*encoder.finalize(200).unwrap()).unwrap();
        let poster = decode(&path, 1).unwrap();
        assert_eq!(poster.frames.len(), 1);
        let size = poster.frames[0].0.resolution();
        assert!(size.into_iter().all(|side| side <= MAX_WIDTH as usize));
        assert!((size[0] as f32 / size[1] as f32 - 320.0 / 4096.0).abs() < 0.005);
        let playback = decode(&path, MAX_FRAMES).unwrap();
        assert_eq!(playback.frames.len(), 2);
        assert_eq!(playback.frames[0].0.resolution(), [320, 4096]);
        assert_eq!(poster.frames[0].1, playback.frames[0].1);
    }

    fn gif_bytes(width: u32, height: u32, frames: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            for index in 0..frames {
                let shade = if index % 2 == 0 { 40 } else { 200 };
                let frame = image::Frame::from_parts(
                    image::RgbaImage::from_pixel(width, height, image::Rgba([shade, 0, 0, 255])),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(100, 1),
                );
                encoder.encode_frame(frame).unwrap();
            }
        }
        bytes
    }

    /// A GIF of a few bytes declaring a 65535x65535 screen is refused
    /// before its canvas (about 17 GB) is allocated.
    #[test]
    fn a_gif_declaring_a_huge_canvas_is_refused() {
        let mut bytes = gif_bytes(1, 1, 2);
        assert!(decode_gif(&bytes, MAX_FRAMES).is_some());
        // The logical screen's width and height, little-endian, after "GIF89a".
        bytes[6..10].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
        assert!(decode_gif(&bytes, 1).is_none());
        assert!(decode_gif(&bytes, MAX_FRAMES).is_none());
    }

    /// A tall GIF's poster fits both sides, as an animated WebP's does, and
    /// playback keeps its resolution.
    #[test]
    fn tall_gif_posters_bound_both_sides() {
        let bytes = gif_bytes(64, 2048, 2);
        let poster = decode_gif(&bytes, 1).unwrap();
        let size = poster.frames[0].0.resolution();
        assert!(size.into_iter().all(|side| side <= MAX_WIDTH as usize));
        let playback = decode_gif(&bytes, MAX_FRAMES).unwrap();
        assert_eq!(playback.frames.len(), 2);
        assert_eq!(playback.frames[0].0.resolution(), [64, 2048]);
    }

    /// Only video containers reach ffmpeg, each with its demuxer pinned:
    /// a sender's `.m3u8` or `.sdp` must not make it fetch from the network.
    #[test]
    fn ffmpeg_reads_only_pinned_video_containers() {
        for (name, format) in [
            ("clip.mp4", Some("mov")),
            ("clip.MOV", Some("mov")),
            ("clip.3gp", Some("mov")),
            ("clip.3gpp", Some("mov")),
            ("clip.webm", Some("matroska")),
            ("clip.quicktime", Some("mov")),
            ("clip.x-m4v", Some("mov")),
            ("clip.x-matroska", Some("matroska")),
            ("list.m3u8", None),
            ("session.sdp", None),
            ("concat.ffconcat", None),
            ("noextension", None),
        ] {
            assert_eq!(ffmpeg_format(Path::new(name)), format, "{name}");
        }
    }

    /// ffmpeg turns a rotated video upright before scaling it, so its
    /// frames are sized from the axes it shows at, not the stored ones.
    #[test]
    fn ffmpeg_sizes_rotated_videos_upright() {
        let size = displayed_size;
        assert_eq!(size("width=1920\nheight=1080\n"), Some((1920, 1080)));
        assert_eq!(
            size("width=1920\r\nheight=1080\r\nrotation=90\r\n"),
            Some((1080, 1920))
        );
        assert_eq!(
            size("width=1920\nheight=1080\nrotation=-90\n"),
            Some((1080, 1920))
        );
        assert_eq!(
            size("width=1920\nheight=1080\nrotation=180\n"),
            Some((1920, 1080))
        );
        assert_eq!(
            size("width=1920\nheight=1080\nTAG:rotate=270\n"),
            Some((1080, 1920))
        );
        // The display matrix wins over a stale tag.
        assert_eq!(
            size("width=1920\nheight=1080\nTAG:rotate=90\nrotation=0\n"),
            Some((1920, 1080))
        );
        assert_eq!(size("width=1920\n"), None);
        assert_eq!(size("width=0\nheight=1080\n"), None);
        assert_eq!(
            size("width=1920\nheight=1080\nrotation=NaN\n"),
            Some((1920, 1080))
        );
        // A portrait video recorded on its side fits the box upright.
        let (width, height) = displayed_size("width=1920\nheight=1080\nrotation=-90\n").unwrap();
        assert_eq!(ffmpeg_size(width, height), (320, 568));
    }

    /// ffmpeg's frames fit the same box as WebP and GIF frames, whatever
    /// shape the sender's video claims.
    #[test]
    fn ffmpeg_frames_fit_both_sides() {
        assert_eq!(ffmpeg_size(1280, 720), (320, 180));
        assert_eq!(ffmpeg_size(200, 101), (200, 100));
        let (width, height) = ffmpeg_size(320, 100_000);
        assert!(height <= MAX_IMAGE_SIDE && height % 2 == 0, "{height}");
        assert!((1..=MAX_WIDTH).contains(&width));
        let (width, height) = ffmpeg_size(100_000, 1);
        assert_eq!((width, height), (MAX_WIDTH, 2));
        let (width, height) = ffmpeg_size(u32::MAX, u32::MAX);
        assert!(width <= MAX_WIDTH && height <= MAX_IMAGE_SIDE);
    }

    /// JPEG orientation rotates the poster's pixels, not just its reported dimensions.
    #[test]
    fn downloaded_jpeg_poster_applies_exif_orientation() {
        use image::ImageEncoder;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rotated.jpg");
        let image = image::RgbImage::from_fn(800, 400, |x, _| {
            image::Rgb(if x < 400 {
                [240, 10, 10]
            } else {
                [10, 10, 240]
            })
        });
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 95);
        // Little-endian TIFF IFD: one SHORT Orientation entry, value 6 (90 degrees clockwise).
        encoder
            .set_exif_metadata(vec![
                0x49, 0x49, 42, 0, 8, 0, 0, 0, 1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0,
                0, 0,
            ])
            .unwrap();
        encoder
            .encode(&image, 800, 400, image::ExtendedColorType::Rgb8)
            .unwrap();
        std::fs::write(&path, bytes).unwrap();
        let decoded = decode(&path, 1).unwrap();
        let poster = &decoded.frames[0].0;
        assert_eq!(poster.resolution(), [160, 320]);
        let top = poster.pixels()[80 * 160 + 80];
        let bottom = poster.pixels()[240 * 160 + 80];
        assert!(top.r() > 200 && top.b() < 30, "red rotates to the top");
        assert!(
            bottom.b() > 200 && bottom.r() < 30,
            "blue rotates to the bottom"
        );
    }

    /// Oversized PNG and animated WebP headers fail the limit check before pixel decoding.
    #[test]
    fn oversized_poster_sources_are_rejected_before_decoding() {
        let dir = tempfile::tempdir().unwrap();
        let png = dir.path().join("huge.png");
        image::RgbImage::from_pixel(8, 8, image::Rgb([80, 120, 180]))
            .save(&png)
            .unwrap();
        let mut bytes = std::fs::read(&png).unwrap();
        bytes[16..20].copy_from_slice(&10_000_u32.to_be_bytes());
        bytes[20..24].copy_from_slice(&10_000_u32.to_be_bytes());
        let mut crc = u32::MAX;
        for byte in &bytes[12..29] {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = (crc >> 1) ^ ((crc & 1).wrapping_neg() & 0xedb8_8320);
            }
        }
        bytes[29..33].copy_from_slice(&(!crc).to_be_bytes());
        std::fs::write(&png, &bytes).unwrap();
        let webp = animated_webp(dir.path(), "huge.webp", 2);
        let mut webp_bytes = std::fs::read(&webp).unwrap();
        assert_eq!(&webp_bytes[12..16], b"VP8X");
        for start in [24, 27] {
            webp_bytes[start..start + 3].copy_from_slice(&9_999_u32.to_le_bytes()[..3]);
        }
        std::fs::write(&webp, &webp_bytes).unwrap();
        for encoded in [&bytes, &webp_bytes] {
            let dimensions = image::ImageReader::new(std::io::Cursor::new(encoded))
                .with_guessed_format()
                .unwrap()
                .into_dimensions()
                .unwrap();
            assert_eq!(dimensions, (10_000, 10_000), "a valid oversized header");
            assert!(
                matches!(
                    image_reader(encoded).unwrap().into_decoder(),
                    Err(image::ImageError::Limits(_))
                ),
                "rejected by limits before decoding pixels"
            );
        }
        assert!(decode_still(&png).is_none());
        assert!(decode_webp(&webp, 1).is_none());
        let oversized_file = dir.path().join("too-many-bytes.png");
        std::fs::File::create(&oversized_file)
            .unwrap()
            .set_len(MAX_IMAGE_BYTES + 1)
            .unwrap();
        assert!(image_source(&oversized_file).is_none());
    }

    #[test]
    fn downloaded_photos_have_small_idle_posters() {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Vec::new();
        for (extension, width, height) in [("jpg", 900, 300), ("png", 300, 900), ("webp", 900, 900)]
        {
            let path = dir.path().join(format!("photo.{extension}"));
            image::RgbImage::from_pixel(width, height, image::Rgb([80, 120, 180]))
                .save(&path)
                .unwrap();
            paths.push(path);
        }
        for path in &paths {
            let poster = first_frame(path).expect("a photo poster");
            assert!(
                poster
                    .resolution()
                    .into_iter()
                    .all(|side| side <= MAX_WIDTH as usize)
            );
        }
        assert!(decode_still(&dir.path().join("missing.jpg")).is_none());
    }

    /// A video being sent gets its picture, size, and length from its bytes.
    #[test]
    fn a_video_says_its_size_and_length_and_shows_a_frame() {
        let bytes = include_bytes!("../tests/fixtures/video/sample.mp4");
        let poster = poster(bytes).expect("an MP4");
        assert_eq!((poster.width, poster.height, poster.seconds), (320, 180, 3));
        let picture = poster.picture.expect("H.264 decodes in-process");
        assert_eq!(picture.width() * 180, picture.height() * 320);
        // Bars of colour, not a blank frame.
        let first = picture.get_pixel(4, picture.height() / 2);
        let last = picture.get_pixel(picture.width() - 4, picture.height() / 2);
        assert_ne!(first, last);
        assert!(super::poster(b"not a video").is_none());
    }

    /// A still has the full size of the video or the one asked for.
    #[test]
    fn a_still_is_as_sharp_as_the_video() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/video/sample.mp4");
        assert_eq!(video_still(&path, 800).expect("a picture").dimensions(), (320, 180));
        assert_eq!(video_still(&path, 160).expect("a picture").dimensions(), (160, 90));
    }

    /// The first part of a file whose index comes first is enough, and a cut index is none.
    #[test]
    fn the_start_of_a_video_gives_a_still() {
        let bytes = include_bytes!("../tests/fixtures/video/sample.mp4");
        if let Some(end) = index_end(bytes) {
            let end = end as usize;
            assert!(still_of_start(&bytes[..end + (bytes.len() - end) / 2], 480).is_some());
            assert!(still_of_start(&bytes[..end - 1], 480).is_none());
        }
        assert!(still_of_start(b"not a video", 480).is_none());
        assert!(still_of_start(&[0, 0, 0, 0, b'f', b'r', b'e', b'e'], 480).is_none());
    }

    /// Phones store upright films lying down and say how to turn them.
    #[test]
    fn a_turned_video_stands_upright() {
        let mut bytes = include_bytes!("../tests/fixtures/video/sample.mp4").to_vec();
        // Every track header: 40 bytes from its version to the matrix
        let heads: Vec<usize> = bytes.windows(4).enumerate().filter(|(_, name)| name == b"tkhd").map(|(at, _)| at).collect();
        for at in heads {
            for (place, value) in [(0, 0i32), (1, 0x10000), (3, -0x10000), (4, 0)] {
                let from = at + 4 + 40 + place * 4;
                bytes[from..from + 4].copy_from_slice(&value.to_be_bytes());
            }
        }
        let poster = poster(&bytes).expect("an MP4");
        assert_eq!((poster.width, poster.height), (180, 320));
        let picture = poster.picture.expect("a picture");
        assert!(picture.height() > picture.width());
        let still = still_at(std::io::Cursor::new(&bytes), bytes.len() as u64, 1.0).expect("a still");
        assert_eq!(still.dimensions(), (180, 320));
    }

    /// Some encoders put the pixel aspect box before the decoder's
    /// configuration in the sample entry; such a video still opens.
    #[test]
    fn a_video_with_its_aspect_box_first_still_opens() {
        let bytes = include_bytes!("../tests/fixtures/video/sample.mp4");
        let find = |name: &[u8]| {
            bytes
                .windows(4)
                .position(|window| window == name)
                .expect("the box")
                - 4
        };
        let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let (avcc, pasp) = (find(b"avcC"), find(b"pasp"));
        assert_eq!(avcc + size(avcc), pasp, "the fixture has them side by side");
        let end = pasp + size(pasp);
        // Swapping two neighbours changes no size or offset around them.
        let mut swapped = bytes.to_vec();
        swapped[avcc..end].copy_from_slice(&[&bytes[pasp..end], &bytes[avcc..pasp]].concat());
        let poster = poster(&swapped).expect("an MP4");
        assert_eq!((poster.width, poster.height), (320, 180));
        assert!(poster.picture.is_some(), "it decodes");
    }

    /// Verifies animated WebP frame disposal.
    #[test]
    fn a_moving_subject_leaves_no_trace_behind() {
        use webp_animation::prelude::*;
        let side = 64u32;
        let square = |x0: u32, y0: u32, color: [u8; 4]| {
            let mut frame = vec![0u8; (side * side * 4) as usize];
            for y in y0..y0 + 16 {
                for x in x0..x0 + 16 {
                    let at = ((y * side + x) * 4) as usize;
                    frame[at..at + 4].copy_from_slice(&color);
                }
            }
            frame
        };
        let mut encoder = Encoder::new((side, side)).expect("encoder");
        encoder
            .add_frame(&square(0, 0, [255, 0, 0, 255]), 0)
            .expect("frame");
        encoder
            .add_frame(&square(40, 40, [0, 255, 0, 255]), 100)
            .expect("frame");
        let webp = encoder.finalize(200).expect("finalizes");
        let dir = std::env::temp_dir().join(format!("whatslight-ghost-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("moving.webp");
        std::fs::write(&path, &webp).expect("writes");
        let decoded = decode(&path, MAX_FRAMES).expect("decodes");
        assert_eq!(decoded.frames.len(), 2);
        let second = &decoded.frames[1].0;
        let old = second.pixels()[8 * second.width() + 8];
        assert_eq!(old.a(), 0, "the first frame's square is gone: {old:?}");
        let new = second.pixels()[48 * second.width() + 48];
        assert!(new.a() > 200, "the second frame's square shows: {new:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn animated_webp_decodes_into_frames() {
        // Two frames 100 ms apart.
        let dir = std::env::temp_dir().join(format!("whatslight-anim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("two.gif");
        {
            let file = std::fs::File::create(&path).expect("file");
            let mut encoder = image::codecs::gif::GifEncoder::new(file);
            encoder
                .set_repeat(image::codecs::gif::Repeat::Infinite)
                .expect("repeat");
            for shade in [40u8, 200u8] {
                let frame = image::Frame::from_parts(
                    image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, shade, shade, 255])),
                    0,
                    0,
                    image::Delay::from_numer_denom_ms(100, 1),
                );
                encoder.encode_frame(frame).expect("frame");
            }
        }
        let decoded = decode(&path, MAX_FRAMES).expect("decodes");
        assert_eq!(decoded.frames.len(), 2);
        assert_eq!(decoded.frames[0].1, Duration::from_millis(100));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_variable_duration_mp4_with_b_frames_keeps_its_timing() {
        if !can_play_video() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("whatslight-mp4-vfr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("variable.mp4");
        let made = Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=3:size=64x48:rate=10",
                "-vf",
                "select='not(eq(mod(n,6),2))*not(eq(mod(n,6),4))*not(eq(mod(n,6),5))'",
                "-fps_mode",
                "vfr",
            ])
            .args(["-c:v", "libx264", "-bf", "2", "-pix_fmt", "yuv420p"])
            .arg(&path)
            .status()
            .is_ok_and(|status| status.success());
        if !made {
            // Skip when this ffmpeg lacks the encoder.
            return;
        }
        let decoded = decode(&path, MAX_FRAMES).expect("decodes");
        let delays: Vec<u128> = decoded
            .frames
            .iter()
            .map(|(_, delay)| delay.as_millis())
            .collect();
        // The frames are 100, 200, and 300 ms apart in display order.
        // Decode order would put the durations in a different order.
        assert_eq!(
            delays,
            [
                100, 200, 300, 100, 200, 300, 100, 200, 300, 100, 200, 300, 100, 200, 100
            ]
        );
        assert_eq!(decoded.frames.len(), 15);
        assert_eq!(decoded.frames[0].0.resolution(), [64, 48]);
        let total: Duration = decoded.frames.iter().map(|(_, delay)| *delay).sum();
        assert_eq!(total, Duration::from_millis(2800), "the whole loop plays");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_still_webp_is_not_an_animation() {
        let dir = std::env::temp_dir().join(format!("whatslight-still-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("still.webp");
        image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255]))
            .save(&path)
            .expect("saves");
        assert!(decode(&path, MAX_FRAMES).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_webp_announcing_an_animation_shows_its_only_frame() {
        // Some sticker makers wrap one still frame in the animation container.
        let dir = std::env::temp_dir().join(format!("whatslight-one-frame-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        let still = dir.join("still.webp");
        image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255]))
            .save(&still)
            .expect("saves");
        let bytes = std::fs::read(&still).expect("reads");
        // The still's bitstream chunk becomes the animation's one frame.
        let mut at = 12;
        let bitstream = loop {
            let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().expect("size")) as usize;
            let end = (at + 8 + size + size % 2).min(bytes.len());
            if matches!(&bytes[at..at + 4], b"VP8L" | b"VP8 ") {
                break &bytes[at..end];
            }
            at = end;
        };
        let chunk = |tag: &[u8], payload: &[u8]| {
            let mut out = tag.to_vec();
            out.extend((payload.len() as u32).to_le_bytes());
            out.extend(payload);
            if !payload.len().is_multiple_of(2) {
                out.push(0);
            }
            out
        };
        // Canvas and frame are 4x4, written as width - 1 and height - 1.
        let side = [3u8, 0, 0];
        let mut header = vec![0x12u8, 0, 0, 0];
        header.extend(side);
        header.extend(side);
        let mut frame = vec![0u8; 6];
        frame.extend(side);
        frame.extend(side);
        frame.extend([100, 0, 0, 0]);
        frame.extend(bitstream);
        let mut body = b"WEBP".to_vec();
        body.extend(chunk(b"VP8X", &header));
        body.extend(chunk(b"ANIM", &[0; 6]));
        body.extend(chunk(b"ANMF", &frame));
        let mut webp = b"RIFF".to_vec();
        webp.extend((body.len() as u32).to_le_bytes());
        webp.extend(body);
        assert!(webp_moves(&webp));
        let path = dir.join("one-frame.webp");
        std::fs::write(&path, &webp).expect("writes");
        let decoded = decode(&path, MAX_FRAMES).expect("decodes");
        assert_eq!(decoded.frames.len(), 1);
        assert!(decode(&still, MAX_FRAMES).is_none(), "a plain still is not");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// WhatsApp stickers can carry their EXIF metadata ahead of the animation.
    #[test]
    fn a_sticker_with_metadata_before_its_frames_still_plays() {
        let dir = tempfile::tempdir().expect("temp");
        let plain = std::fs::read(animated_webp(dir.path(), "plain.webp", 3)).expect("reads");
        assert_eq!(&plain[12..16], b"VP8X");
        let mut bytes = plain[..30].to_vec();
        bytes[20] |= 0x08;
        bytes.extend_from_slice(b"EXIF");
        bytes.extend_from_slice(&8u32.to_le_bytes());
        bytes.extend_from_slice(b"MM\0*\0\0\0\x08");
        bytes.extend_from_slice(&plain[30..]);
        let size = (bytes.len() - 8) as u32;
        bytes[4..8].copy_from_slice(&size.to_le_bytes());
        let path = dir.path().join("sticker.webp");
        std::fs::write(&path, &bytes).expect("writes");
        assert!(webp_moves(&bytes));
        let decoded = decode(&path, MAX_FRAMES).expect("decodes");
        assert_eq!(decoded.frames.len(), 3);
    }

    #[test]
    fn a_webp_moves_when_its_header_says_so() {
        // A colour profile ahead of the animation chunk, as other apps write.
        let mut moving = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x22\0\0\0\0\0\0\0\0\0".to_vec();
        moving.extend_from_slice(b"ICCP\x00\x01\0\0");
        moving.extend(std::iter::repeat_n(0u8, 256));
        moving.extend_from_slice(b"ANIM");
        assert!(webp_moves(&moving[..64]), "the VP8X flag is enough");
        let still = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x10\0\0\0\0\0\0\0\0\0";
        assert!(!webp_moves(still), "alpha alone is not motion");
        assert!(!webp_moves(b"RIFF\0\0\0\0WEBPVP8 \0\0\0\0\x02\0\0\0"));
        assert!(webp_moves(b"RIFF\0\0\0\0WEBPANIM"));
        assert!(!webp_moves(b"GIF89aANIM"));
        assert!(!webp_moves(b"RIFF"));
    }

    /// An animated WebP of `count` 8x8 frames that all differ.
    fn animated_webp(dir: &Path, name: &str, count: i32) -> PathBuf {
        let mut encoder = webp_animation::Encoder::new((8, 8)).expect("encoder");
        for index in 0..count {
            let shade = (index * 255 / count) as u8;
            let frame =
                image::RgbaImage::from_pixel(8, 8, image::Rgba([shade, 0, 255 - shade, 255]));
            encoder.add_frame(&frame, index * 40).expect("frame");
        }
        let webp = encoder.finalize(count * 40).expect("finalizes");
        let path = dir.join(name);
        std::fs::write(&path, &*webp).expect("writes");
        path
    }

}

#[cfg(test)]
mod probe {
    use super::*;
    use std::time::Instant;

    /// Decodes the file in `WHATSLIGHT_MP4_PROBE`:
    /// `WHATSLIGHT_MP4_PROBE=some.mp4 cargo test --all-features probe -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs a file to look at"]
    fn decodes_the_file_named_by_the_environment() {
        let Some(path) = std::env::var_os("WHATSLIGHT_MP4_PROBE") else {
            return;
        };
        let started = Instant::now();
        let decoded = decode_mp4(Path::new(&path), MAX_FRAMES).expect("decodes in-process");
        eprintln!(
            "{} frames of {:?}, first delay {:?}, in {:?}",
            decoded.frames.len(),
            decoded.frames[0].0.resolution(),
            decoded.frames[0].1,
            started.elapsed()
        );
        assert!(!decoded.frames.is_empty());
        let started = Instant::now();
        let bytes = std::fs::read(&path).expect("the file");
        let poster = poster(&bytes).expect("its size and length");
        eprintln!(
            "poster {:?} of {}x{}, {} s, in {:?}",
            poster.picture.as_ref().map(|picture| picture.dimensions()),
            poster.width,
            poster.height,
            poster.seconds,
            started.elapsed()
        );
    }
}
