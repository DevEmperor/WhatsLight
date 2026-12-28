//! Photos the way they leave this computer: upright, and without the place, the camera and the other notes a file
//! carries. ZapFast sends JPEG files unchanged.

use image::{DynamicImage, ImageDecoder, ImageReader, metadata::Orientation};

pub(super) struct Photo {
    pub picture: DynamicImage,
    pub jpeg: Vec<u8>,
}

/// The pixels the way the file says they are to be seen.
pub(super) fn upright(bytes: &[u8]) -> Result<DynamicImage, String> {
    read(bytes).map(|(picture, ..)| picture)
}

/// The same, with whether it is a JPEG and how it had to be turned.
fn read(bytes: &[u8]) -> Result<(DynamicImage, bool, Orientation), String> {
    let reader = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|error| error.to_string())?;
    let is_jpeg = reader.format() == Some(image::ImageFormat::Jpeg);
    let mut decoder = reader.into_decoder().map_err(|error| error.to_string())?;
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut picture =
        DynamicImage::from_decoder(decoder).map_err(|error| error.to_string())?;
    picture.apply_orientation(orientation);
    Ok((picture, is_jpeg, orientation))
}

/// Keeps the pixels of a JPEG untouched where possible. Everything else is encoded anew.
pub(super) fn prepare(bytes: &[u8]) -> Result<Photo, String> {
    let (mut picture, is_jpeg, orientation) = read(bytes)?;
    if picture.color().has_alpha() {
        picture = on_white(&picture);
    }
    let clean = (is_jpeg && orientation == Orientation::NoTransforms)
        .then(|| without_notes(bytes))
        .flatten();
    let jpeg = match clean {
        Some(jpeg) => jpeg,
        None => {
            let mut jpeg = Vec::new();
            let quality = if is_jpeg { 92 } else { 88 };
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality)
                .encode_image(&picture.to_rgb8())
                .map_err(|error| error.to_string())?;
            jpeg
        }
    };
    Ok(Photo { picture, jpeg })
}

/// JPEG has no transparency, and what is transparent is usually black underneath.
fn on_white(picture: &DynamicImage) -> DynamicImage {
    let mut pixels = picture.to_rgba8();
    for pixel in pixels.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in 0..3 {
            pixel[channel] =
                ((u16::from(pixel[channel]) * alpha + 255 * (255 - alpha)) / 255) as u8;
        }
        pixel[3] = 255;
    }
    DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(pixels).to_rgb8())
}

/// The same JPEG with only what is needed to draw it. What follows the picture, such as the clip of a motion photo, goes
/// too. `None` if the file is not built as expected.
fn without_notes(jpeg: &[u8]) -> Option<Vec<u8>> {
    let mut clean = jpeg.get(..2).filter(|start| *start == [0xff, 0xd8])?.to_vec();
    let mut at = 2;
    loop {
        // Any number of fill bytes may stand before a marker
        while jpeg.get(at..at + 2)? == [0xff, 0xff] {
            at += 1;
        }
        let &[0xff, marker] = jpeg.get(at..at + 2)? else {
            return None;
        };
        if marker == 0xd9 {
            clean.extend([0xff, 0xd9]);
            return Some(clean);
        }
        let length = usize::from(u16::from_be_bytes(jpeg.get(at + 2..at + 4)?.try_into().ok()?));
        let segment = jpeg.get(at..at + 2 + length).filter(|_| length >= 2)?;
        let keep = match marker {
            // The color profile, but not the second pictures some cameras list here
            0xe2 => segment[4..].starts_with(b"ICC_PROFILE\0"),
            // JFIF and Adobe say how to read the colors
            0xe0 => segment[4..].starts_with(b"JFIF\0"),
            0xee => true,
            0xe1..=0xef | 0xfe => false,
            _ => true,
        };
        if keep {
            clean.extend(segment);
        }
        at += segment.len();
        if marker == 0xda {
            // The pixels end at the next marker that is not a restart or a stuffed byte
            let end = at
                + jpeg.get(at..)?.windows(2).position(|pair| {
                    pair[0] == 0xff && !matches!(pair[1], 0x00 | 0xff | 0xd0..=0xd7)
                })?;
            clean.extend(&jpeg[at..end]);
            at = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::ImageEncoder;

    /// A picture that is red on the left and blue on the right, with a place in its notes.
    fn photo(orientation: u8) -> Vec<u8> {
        let picture = image::RgbImage::from_fn(64, 32, |x, _| {
            if x < 32 { image::Rgb([220, 20, 20]) } else { image::Rgb([20, 20, 220]) }
        });
        let mut notes = vec![b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0];
        notes.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0, 0, 0, 0, 0]);
        notes.extend(b"GPS 48.1374 11.5755");
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, 95);
        encoder.set_exif_metadata(notes).unwrap();
        encoder.set_icc_profile(b"a color profile".to_vec()).unwrap();
        encoder.encode_image(&picture).unwrap();
        bytes
    }

    fn has(bytes: &[u8], text: &[u8]) -> bool {
        bytes.windows(text.len()).any(|part| part == text)
    }

    #[test]
    fn the_place_goes_and_the_pixels_stay() {
        let mut original = photo(1);
        original.extend(b"the clip of a motion photo");
        assert!(has(&original, b"GPS"));
        let sent = prepare(&original).unwrap();
        assert!(!has(&sent.jpeg, b"GPS") && !has(&sent.jpeg, b"Exif") && !has(&sent.jpeg, b"clip"));
        assert!(has(&sent.jpeg, b"a color profile"));
        let before = image::load_from_memory(&original).unwrap();
        assert_eq!(image::load_from_memory(&sent.jpeg).unwrap(), before);
        assert_eq!(sent.picture, before);
    }

    #[test]
    fn a_turned_photo_is_sent_upright() {
        let sent = prepare(&photo(6)).unwrap();
        assert!(!has(&sent.jpeg, b"GPS"));
        let shown = image::load_from_memory(&sent.jpeg).unwrap().to_rgb8();
        assert_eq!((shown.width(), shown.height()), (32, 64));
        assert_eq!((sent.picture.width(), sent.picture.height()), (32, 64));
        assert!(shown[(16, 8)][0] > 180 && shown[(16, 56)][2] > 180);
    }

    #[test]
    fn transparent_becomes_white() {
        let picture = image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 0]));
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(&picture, 8, 8, image::ExtendedColorType::Rgba8)
            .unwrap();
        let shown = image::load_from_memory(&prepare(&png).unwrap().jpeg).unwrap().to_rgb8();
        assert!(shown[(4, 4)][0] > 250);
    }

    #[test]
    fn a_damaged_file_is_refused() {
        assert!(prepare(b"\xff\xd8\xff\xe1\x00").is_err());
        assert_eq!(without_notes(b"\xff\xd8\xff\xe1\x00\x01"), None);
        assert_eq!(without_notes(b""), None);
    }
}
