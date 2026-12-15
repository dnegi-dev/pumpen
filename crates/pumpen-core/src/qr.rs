//! QR decoding from greyscale pixels with `rqrr` (task #27, ADR 0007).
//!
//! `pumpen-web` turns camera frames and photos into pixels; this module finds the first QR code
//! in them. It is pure Rust and needs no browser API, so it is tested natively with `cargo test`.

use std::fmt;

/// Errors from building a pixel buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrError {
    /// The pixel buffer length does not equal the size the image needs.
    BufferLength { expected: usize, actual: usize },
    /// The image is too large to address with a `usize` on this platform.
    TooLarge { width: u32, height: u32 },
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BufferLength { expected, actual } => {
                write!(f, "pixel buffer has {actual} bytes, expected {expected}")
            }
            Self::TooLarge { width, height } => {
                write!(f, "image of {width} x {height} pixels is too large")
            }
        }
    }
}

impl std::error::Error for QrError {}

/// A greyscale image: one byte per pixel, row by row, 0 is black and 255 is white.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrayImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl GrayImage {
    /// Wraps a pixel buffer. The buffer length must equal `width × height`.
    pub fn new(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, QrError> {
        let expected = expected_len(width, height, 1)?;
        if pixels.len() != expected {
            return Err(QrError::BufferLength {
                expected,
                actual: pixels.len(),
            });
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }
}

/// Converts RGBA pixels to greyscale with the integer luma `(77·R + 150·G + 43·B) >> 8`.
///
/// Alpha is ignored. The buffer length must be `4 × width × height`. The weights add up to 270,
/// so a white pixel gives 268; the result is clamped to 255.
pub fn rgba_to_gray(width: u32, height: u32, rgba: &[u8]) -> Result<GrayImage, QrError> {
    let expected = expected_len(width, height, 4)?;
    if rgba.len() != expected {
        return Err(QrError::BufferLength {
            expected,
            actual: rgba.len(),
        });
    }
    let (pixels_rgba, _) = rgba.as_chunks::<4>();
    let pixels = pixels_rgba
        .iter()
        .map(|&[r, g, b, _alpha]| luma(r, g, b))
        .collect();
    Ok(GrayImage {
        width,
        height,
        pixels,
    })
}

/// Decodes the first QR code in the image and returns its text, trimmed.
///
/// This is the fallback decoder, used when ZXing cannot be loaded (task #120). It tries the
/// pixels as they are, then once more with every pixel inverted, so light-on-dark codes are read
/// too. Returns `None` when no code is found, when the code has no text after trimming, or when
/// the image is empty or inconsistent. It never panics.
pub fn decode_qr(image: &GrayImage) -> Option<String> {
    let width = usize::try_from(image.width).ok()?;
    let height = usize::try_from(image.height).ok()?;
    if width == 0 || height == 0 || image.pixels.len() != width.checked_mul(height)? {
        return None;
    }
    let pixels = image.pixels.as_slice();
    decode_pass(width, height, |x, y| pixels[y * width + x])
        .or_else(|| decode_pass(width, height, |x, y| 255 - pixels[y * width + x]))
}

/// One decoding pass over `width × height` pixels given by `pixel(x, y)`.
fn decode_pass(width: usize, height: usize, pixel: impl Fn(usize, usize) -> u8) -> Option<String> {
    let mut prepared = rqrr::PreparedImage::prepare_from_greyscale(width, height, pixel);
    prepared.detect_grids().into_iter().find_map(|grid| {
        let (_, text) = grid.decode().ok()?;
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

/// Number of bytes a `width × height` image needs at `bytes_per_pixel`.
fn expected_len(width: u32, height: u32, bytes_per_pixel: usize) -> Result<usize, QrError> {
    (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(bytes_per_pixel))
        .ok_or(QrError::TooLarge { width, height })
}

fn luma(r: u8, g: u8, b: u8) -> u8 {
    let y = (77 * u32::from(r) + 150 * u32::from(g) + 43 * u32::from(b)) >> 8;
    u8::try_from(y).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gray_image_accepts_exact_buffer_length() {
        let image = GrayImage::new(3, 2, vec![0; 6]).unwrap();
        assert_eq!((image.width, image.height, image.pixels.len()), (3, 2, 6));
    }

    #[test]
    fn gray_image_rejects_wrong_buffer_length_without_panic() {
        assert_eq!(
            GrayImage::new(3, 2, vec![0; 5]),
            Err(QrError::BufferLength {
                expected: 6,
                actual: 5
            })
        );
        assert_eq!(
            GrayImage::new(3, 2, vec![0; 7]),
            Err(QrError::BufferLength {
                expected: 6,
                actual: 7
            })
        );
    }

    #[test]
    fn rgba_to_gray_rejects_wrong_buffer_length_without_panic() {
        assert_eq!(
            rgba_to_gray(2, 1, &[0; 7]),
            Err(QrError::BufferLength {
                expected: 8,
                actual: 7
            })
        );
        assert_eq!(
            rgba_to_gray(2, 1, &[0; 9]),
            Err(QrError::BufferLength {
                expected: 8,
                actual: 9
            })
        );
        assert_eq!(
            rgba_to_gray(u32::MAX, u32::MAX, &[]),
            Err(QrError::TooLarge {
                width: u32::MAX,
                height: u32::MAX
            })
        );
    }

    #[test]
    fn rgba_to_gray_uses_integer_luma_for_primaries_and_white() {
        let rgba = [
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 255, 255, // white
        ];
        let image = rgba_to_gray(4, 1, &rgba).unwrap();
        assert_eq!(image.pixels, vec![76, 149, 42, 255]);
    }

    #[test]
    fn rgba_to_gray_ignores_alpha() {
        let opaque = rgba_to_gray(1, 1, &[10, 200, 90, 255]).unwrap();
        let transparent = rgba_to_gray(1, 1, &[10, 200, 90, 0]).unwrap();
        assert_eq!(opaque.pixels, transparent.pixels);
    }

    #[test]
    fn decode_returns_none_for_empty_and_tiny_images() {
        let empty = GrayImage::new(0, 0, Vec::new()).unwrap();
        assert_eq!(decode_qr(&empty), None);
        let one = GrayImage::new(1, 1, vec![0]).unwrap();
        assert_eq!(decode_qr(&one), None);
        let zero_height = GrayImage::new(5, 0, Vec::new()).unwrap();
        assert_eq!(decode_qr(&zero_height), None);
    }

    #[test]
    fn decode_returns_none_for_inconsistent_public_fields() {
        let image = GrayImage {
            width: 4,
            height: 4,
            pixels: vec![255; 3],
        };
        assert_eq!(decode_qr(&image), None);
    }

    #[test]
    fn decode_returns_none_for_blank_white_image() {
        let image = GrayImage::new(64, 64, vec![255; 64 * 64]).unwrap();
        assert_eq!(decode_qr(&image), None);
    }

    #[test]
    fn decode_never_panics_on_small_noise_images() {
        // Deterministic pseudo-random bytes (xorshift), a range of tiny sizes.
        let mut state: u32 = 0x2545_F491;
        for side in 1..=40u32 {
            let pixels = (0..side * side)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    (state & 0xFF) as u8
                })
                .collect();
            let image = GrayImage::new(side, side, pixels).unwrap();
            let _ = decode_qr(&image);
        }
    }

    /// A QR code for `https://example.org/p/42` (ZXing writer, level M), 25 × 25 modules plus a
    /// four-module quiet zone, as half-block text: `█` both rows black, `▀` top black, `▄`
    /// bottom black, space both white.
    const FIXTURE: [&str; 17] = [
        "                                 ",
        "                                 ",
        "    █▀▀▀▀▀█  ▀█▀▀▄▀▄█ █▀▀▀▀▀█    ",
        "    █ ███ █ █ █▄▄▄▄ ▀ █ ███ █    ",
        "    █ ▀▀▀ █ █▄▀█▀▄▄▄▀ █ ▀▀▀ █    ",
        "    ▀▀▀▀▀▀▀ █▄█▄█ █ █ ▀▀▀▀▀▀▀    ",
        "    █▄███▀▀▄▄ ▀ ██   ▄▀█▀▀▀▄     ",
        "    ▀▄█▀ ▄▀▄▀█▀▀ ▀███ ▄█ ▀ ▀█    ",
        "    ▄▀ ▀▄ ▀ ██▀ ▄▀█▀▄▀▀▄▀▄▀█▀    ",
        "    █ █▄█ ▀▄▀▀▄ ▄  █▄▄███▀ ▀█    ",
        "    ▀   ▀ ▀▀█ ▀ ▀█ ▄█▀▀▀█▄▀      ",
        "    █▀▀▀▀▀█ ▄ ██▀▀█ █ ▀ █▄▀▀█    ",
        "    █ ███ █ ██▄▀█▀▄█▀██▀█▄█▄▄    ",
        "    █ ▀▀▀ █ ▀█ ▄█ ▀▀▄▄ ▄▄█▀ █    ",
        "    ▀▀▀▀▀▀▀ ▀ ▀  ▀   ▀▀▀▀▀▀▀▀    ",
        "                                 ",
        "                                 ",
    ];
    const FIXTURE_TEXT: &str = "https://example.org/p/42";

    /// Renders the fixture at `scale` pixels per module; `dark_on_light` false inverts it.
    fn fixture_image(scale: usize, dark_on_light: bool) -> GrayImage {
        let lines: Vec<Vec<char>> = FIXTURE.iter().map(|l| l.chars().collect()).collect();
        let modules_w = lines[0].len();
        let modules_h = lines.len() * 2;
        let black = |x: usize, y: usize| {
            let c = lines[y / 2][x];
            match c {
                '█' => true,
                '▀' => y.is_multiple_of(2),
                '▄' => y % 2 == 1,
                _ => false,
            }
        };
        let (w, h) = (modules_w * scale, modules_h * scale);
        let mut pixels = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let dark = black(x / scale, y / scale);
                pixels.push(if dark == dark_on_light { 0 } else { 255 });
            }
        }
        GrayImage::new(w as u32, h as u32, pixels).unwrap()
    }

    #[test]
    fn decode_reads_a_normal_code() {
        assert_eq!(
            decode_qr(&fixture_image(6, true)).as_deref(),
            Some(FIXTURE_TEXT)
        );
    }

    #[test]
    fn decode_reads_an_inverted_code_in_a_second_pass() {
        assert_eq!(
            decode_qr(&fixture_image(6, false)).as_deref(),
            Some(FIXTURE_TEXT)
        );
    }
}
