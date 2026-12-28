//! Reads a picture without letting its header ask for any amount of memory.
//!
//! ZapFast's module of this name loads pictures for its window. Qt does that here, so only what the engine asks for is
//! left.

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits};

/// The longest side and the most memory a photo may take.
const MAX_SIDE: u32 = 30_000;
const MAX_BYTES: u64 = 512 * 1024 * 1024;

/// The whole picture, turned the way it is shown.
pub(crate) fn decode_photo(bytes: &[u8]) -> Result<DynamicImage, String> {
    let limits = || {
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_SIDE);
        limits.max_image_height = Some(MAX_SIDE);
        limits.max_alloc = Some(MAX_BYTES);
        limits
    };
    let read = || {
        let mut reader = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
        let format = reader.format();
        reader.limits(limits());
        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut left = limits();
        left.reserve(decoder.total_bytes())?;
        decoder.set_limits(left)?;
        let mut picture = DynamicImage::from_decoder(decoder)?;
        if format != Some(ImageFormat::WebP) {
            picture.apply_orientation(orientation);
        }
        Ok::<_, image::ImageError>(picture)
    };
    read().map_err(|error| error.to_string())
}
