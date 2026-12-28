//! Not the real egui. ZapFast draws with egui, WhatsLight with Qt. ZapFast's engine still passes pictures around as
//! `egui::ColorImage` and asks for a new frame through `egui::Context`. This crate offers just these types under
//! the same names, so the engine's files stay as they are and fixes from ZapFast can be merged.
//!
//! Everything here is plain data. A "texture" only keeps the latest picture, which the bridge hands to Qt.

use std::ops::Sub;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// A colour with premultiplied alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Color32([u8; 4]);

impl Color32 {
    pub const TRANSPARENT: Self = Self([0, 0, 0, 0]);
    pub const BLACK: Self = Self([0, 0, 0, 255]);
    pub const WHITE: Self = Self([255, 255, 255, 255]);
    pub const RED: Self = Self([255, 0, 0, 255]);

    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self([r, g, b, 255])
    }

    pub const fn from_rgba_premultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self([r, g, b, a])
    }

    pub fn from_rgba_unmultiplied(r: u8, g: u8, b: u8, a: u8) -> Self {
        let part = |value: u8| ((u32::from(value) * u32::from(a) + 127) / 255) as u8;
        Self([part(r), part(g), part(b), a])
    }

    pub const fn r(self) -> u8 {
        self.0[0]
    }

    pub const fn g(self) -> u8 {
        self.0[1]
    }

    pub const fn b(self) -> u8 {
        self.0[2]
    }

    pub const fn a(self) -> u8 {
        self.0[3]
    }

    pub const fn to_array(self) -> [u8; 4] {
        self.0
    }

    pub fn to_srgba_unmultiplied(self) -> [u8; 4] {
        let [r, g, b, a] = self.0;
        if a == 0 || a == 255 {
            return self.0;
        }
        let part = |value: u8| {
            ((u32::from(value) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8
        };
        [part(r), part(g), part(b), a]
    }
}

impl std::ops::Index<usize> for Color32 {
    type Output = u8;

    fn index(&self, index: usize) -> &u8 {
        &self.0[index]
    }
}

/// A picture in memory, row by row from the top.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ColorImage {
    resolution: [usize; 2],
    pixels: Vec<Color32>,
}

impl std::fmt::Debug for ColorImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorImage")
            .field("resolution", &self.resolution)
            .finish_non_exhaustive()
    }
}

impl ColorImage {
    /// Panics if the number of pixels does not fit the resolution.
    pub fn new(resolution: [usize; 2], pixels: Vec<Color32>) -> Self {
        assert_eq!(resolution[0] * resolution[1], pixels.len());
        Self { resolution, pixels }
    }

    pub fn filled(resolution: [usize; 2], color: Color32) -> Self {
        Self::new(resolution, vec![color; resolution[0] * resolution[1]])
    }

    /// Some picture for tests.
    pub fn example() -> Self {
        let pixel = |i: usize| Color32::from_rgb((i % 16 * 16) as u8, (i / 16 * 16) as u8, 128);
        Self::new([16, 16], (0..256).map(pixel).collect())
    }

    pub fn from_rgba_unmultiplied(resolution: [usize; 2], rgba: &[u8]) -> Self {
        Self::from_pixels(resolution, rgba, Color32::from_rgba_unmultiplied)
    }

    pub fn from_rgba_premultiplied(resolution: [usize; 2], rgba: &[u8]) -> Self {
        Self::from_pixels(resolution, rgba, Color32::from_rgba_premultiplied)
    }

    fn from_pixels(resolution: [usize; 2], rgba: &[u8], color: fn(u8, u8, u8, u8) -> Color32) -> Self {
        assert_eq!(resolution[0] * resolution[1] * 4, rgba.len());
        let pixels = rgba.chunks_exact(4).map(|p| color(p[0], p[1], p[2], p[3])).collect();
        Self::new(resolution, pixels)
    }

    pub fn resolution(&self) -> [usize; 2] {
        self.resolution
    }

    pub fn size(&self) -> [usize; 2] {
        self.resolution
    }

    pub fn width(&self) -> usize {
        self.resolution[0]
    }

    pub fn height(&self) -> usize {
        self.resolution[1]
    }

    pub fn pixels(&self) -> &[Color32] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [Color32] {
        &mut self.pixels
    }

    /// The pixels as red, green, blue, alpha.
    pub fn as_raw(&self) -> &[u8] {
        self.pixels.as_flattened_bytes()
    }
}

trait FlattenedBytes {
    fn as_flattened_bytes(&self) -> &[u8];
}

impl FlattenedBytes for Vec<Color32> {
    fn as_flattened_bytes(&self) -> &[u8] {
        // SAFETY: Color32 is a transparent-in-memory [u8; 4] without padding (repr(C) with one field), so the
        // pixels are exactly four times as many initialized bytes.
        unsafe { std::slice::from_raw_parts(self.as_ptr().cast::<u8>(), self.len() * 4) }
    }
}

impl std::ops::Index<(usize, usize)> for ColorImage {
    type Output = Color32;

    fn index(&self, (x, y): (usize, usize)) -> &Color32 {
        &self.pixels[y * self.resolution[0] + x]
    }
}

impl std::ops::IndexMut<(usize, usize)> for ColorImage {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Color32 {
        &mut self.pixels[y * self.resolution[0] + x]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pos2 {
    pub x: f32,
    pub y: f32,
}

impl Pos2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
}

pub const fn pos2(x: f32, y: f32) -> Pos2 {
    Pos2 { x, y }
}

impl Sub for Pos2 {
    type Output = Vec2;

    fn sub(self, other: Self) -> Vec2 {
        vec2(self.x - other.x, self.y - other.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: Pos2,
    pub max: Pos2,
}

impl Rect {
    pub const fn from_min_max(min: Pos2, max: Pos2) -> Self {
        Self { min, max }
    }

    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    pub fn center(&self) -> Pos2 {
        pos2((self.min.x + self.max.x) / 2.0, (self.min.y + self.max.y) / 2.0)
    }
}

/// Real egui scales pictures with these on the graphics card, Qt decides that itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextureOptions;

impl TextureOptions {
    pub const LINEAR: Self = Self;
}

/// The latest picture of something that changes, for example a video. Clones share it.
#[derive(Clone)]
pub struct TextureHandle {
    image: Arc<Mutex<Arc<ColorImage>>>,
    changes: Arc<AtomicU64>,
}

impl TextureHandle {
    pub fn set(&mut self, image: impl Into<Arc<ColorImage>>, _options: TextureOptions) {
        *lock(&self.image) = image.into();
        self.changes.fetch_add(1, Ordering::Release);
    }

    pub fn image(&self) -> Arc<ColorImage> {
        lock(&self.image).clone()
    }

    /// Grows with every new picture, so a reader sees whether it already has the latest one.
    pub fn changes(&self) -> u64 {
        self.changes.load(Ordering::Acquire)
    }

    pub fn resolution(&self) -> [usize; 2] {
        lock(&self.image).resolution()
    }
}

type Repaint = Arc<dyn Fn(Duration) + Send + Sync>;

/// Lets the engine ask the interface for a new frame. Clones share the same interface.
#[derive(Clone, Default)]
pub struct Context {
    repaint: Arc<Mutex<Option<Repaint>>>,
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Context").finish_non_exhaustive()
    }
}

impl Context {
    /// `repaint` is called from any thread with the time until the frame is needed.
    pub fn new(repaint: impl Fn(Duration) + Send + Sync + 'static) -> Self {
        Self {
            repaint: Arc::new(Mutex::new(Some(Arc::new(repaint)))),
        }
    }

    pub fn request_repaint(&self) {
        self.request_repaint_after(Duration::ZERO);
    }

    pub fn request_repaint_after(&self, delay: Duration) {
        let repaint = lock(&self.repaint).clone();
        if let Some(repaint) = repaint {
            repaint(delay);
        }
    }

    pub fn load_texture(
        &self,
        _name: impl Into<String>,
        image: impl Into<Arc<ColorImage>>,
        _options: TextureOptions,
    ) -> TextureHandle {
        TextureHandle {
            image: Arc::new(Mutex::new(image.into())),
            changes: Arc::new(AtomicU64::new(1)),
        }
    }
}

/// How egui hands files around.
pub mod load {
    use std::sync::Arc;

    #[derive(Clone, Debug)]
    pub enum Bytes {
        Static(&'static [u8]),
        Shared(Arc<[u8]>),
    }

    impl std::ops::Deref for Bytes {
        type Target = [u8];

        fn deref(&self) -> &[u8] {
            match self {
                Self::Static(bytes) => bytes,
                Self::Shared(bytes) => bytes,
            }
        }
    }

    impl AsRef<[u8]> for Bytes {
        fn as_ref(&self) -> &[u8] {
            self
        }
    }

    impl From<Vec<u8>> for Bytes {
        fn from(bytes: Vec<u8>) -> Self {
            Self::Shared(bytes.into())
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_bytes_follow_the_pixels() {
        let mut image = ColorImage::filled([2, 1], Color32::BLACK);
        image[(1, 0)] = Color32::from_rgb(1, 2, 3);
        assert_eq!(image.as_raw(), [0, 0, 0, 255, 1, 2, 3, 255]);
    }

    #[test]
    fn alpha_is_multiplied_once() {
        let half = Color32::from_rgba_unmultiplied(200, 100, 0, 128);
        assert_eq!(half.to_array(), [100, 50, 0, 128]);
        assert_eq!(Color32::from_rgba_unmultiplied(9, 8, 7, 255), Color32::from_rgb(9, 8, 7));
        assert_eq!(Color32::from_rgba_unmultiplied(9, 8, 7, 0), Color32::TRANSPARENT);
    }

    #[test]
    fn a_reader_sees_the_latest_picture() {
        let mut writer = Context::default().load_texture("video", ColorImage::default(), TextureOptions::LINEAR);
        let reader = writer.clone();
        let before = reader.changes();
        writer.set(ColorImage::filled([4, 2], Color32::WHITE), TextureOptions::LINEAR);
        assert!(reader.changes() > before);
        assert_eq!(reader.resolution(), [4, 2]);
    }
}
