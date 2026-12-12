//! Decodes the committed greyscale fixtures (task #27, ADR 0007).
//!
//! The fixtures are raw 8-bit greyscale bytes, row by row, with the size in the file name. They
//! were generated once outside the repository with the `qrcode` Python package and Pillow; the
//! generator is not committed, so no crate is needed to make new ones.

use pumpen_core::qr::{GrayImage, decode_qr};

const CODE: &str = "PUMPEN-TEST-001";

fn image(width: u32, height: u32, bytes: &'static [u8]) -> GrayImage {
    GrayImage::new(width, height, bytes.to_vec()).expect("fixture size matches its file name")
}

#[test]
fn decodes_plain_code() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/pumpen_test_001_240x240.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn decodes_code_rotated_by_90_degrees() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/pumpen_test_001_rot90_240x240.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn decodes_half_size_code() {
    let img = image(
        120,
        120,
        include_bytes!("fixtures/pumpen_test_001_half_120x120.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn decodes_code_with_mild_noise() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/pumpen_test_001_noise_240x240.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn decodes_code_rotated_by_90_degrees_at_half_size_with_noise() {
    let img = image(
        120,
        120,
        include_bytes!("fixtures/pumpen_test_001_rot90_half_noise_120x120.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn returns_text_trimmed() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/pumpen_test_001_padded_240x240.gray"),
    );
    assert_eq!(decode_qr(&img).as_deref(), Some(CODE));
}

#[test]
fn blank_white_frame_has_no_code() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/blank_white_240x240.gray"),
    );
    assert_eq!(decode_qr(&img), None);
}

#[test]
fn frame_without_code_has_no_code() {
    let img = image(
        240,
        240,
        include_bytes!("fixtures/no_code_pattern_240x240.gray"),
    );
    assert_eq!(decode_qr(&img), None);
}
