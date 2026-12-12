//! Platform adapter `image`. Owned by task #36.
//!
//! Decodes a picked or captured photo for the QR fallback, and scales an avatar photo to a
//! square JPEG data URL. The browser does the decoding (`createImageBitmap`); the pixel work
//! uses a canvas. QR decoding itself is in `pumpen-core` (ADR 0007).
#![allow(dead_code)] // Used by the identify and first-start screens (#40, #39).

use pumpen_core::qr::{GrayImage, decode_qr, rgba_to_gray};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, CanvasRenderingContext2d, File, HtmlCanvasElement, ImageBitmap};

/// Longest side of a photo used for QR decoding. Large photos are scaled down first: this keeps
/// memory low on phones and is still far more than a machine code needs.
const PHOTO_MAX_SIDE: u32 = 1600;

/// A photo could not be read or turned into pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// The browser could not read the file as an image; the text says why.
    Unreadable(String),
    /// The browser refused a canvas or pixel operation; the text says why.
    Browser(String),
}

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImageError::Unreadable(msg) => write!(f, "could not read the photo: {msg}"),
            ImageError::Browser(msg) => write!(f, "the browser could not process the photo: {msg}"),
        }
    }
}

impl std::error::Error for ImageError {}

/// Decodes a photo and returns the text of the first QR code in it.
///
/// `Ok(None)` means the photo was read but holds no QR code with text.
pub async fn decode_photo(file: &File) -> Result<Option<String>, ImageError> {
    let bitmap = bitmap_from_file(file).await?;
    let (width, height) = fit_within(bitmap.width(), bitmap.height(), PHOTO_MAX_SIDE);
    let (_, ctx) = canvas(width, height)?;
    ctx.draw_image_with_image_bitmap_and_dw_and_dh(
        &bitmap,
        0.0,
        0.0,
        f64::from(width),
        f64::from(height),
    )
    .map_err(browser_error)?;
    bitmap.close();
    let gray = gray_pixels(&ctx, width, height)?;
    Ok(decode_qr(&gray))
}

/// Scales a photo to a `size × size` square JPEG, centre-cropped, as a `data:image/jpeg;base64,`
/// URL. Transparent pixels become white.
pub async fn scale_to_square_jpeg(file: &File, size: u32) -> Result<String, ImageError> {
    let bitmap = bitmap_from_file(file).await?;
    let (bw, bh) = (bitmap.width(), bitmap.height());
    let side = bw.min(bh);
    if side == 0 {
        return Err(ImageError::Unreadable("the image has no size".to_string()));
    }
    let sx = f64::from((bw - side) / 2);
    let sy = f64::from((bh - side) / 2);
    let (canvas, ctx) = canvas(size, size)?;
    ctx.set_fill_style_str("#ffffff");
    ctx.fill_rect(0.0, 0.0, f64::from(size), f64::from(size));
    ctx.draw_image_with_image_bitmap_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        &bitmap,
        sx,
        sy,
        f64::from(side),
        f64::from(side),
        0.0,
        0.0,
        f64::from(size),
        f64::from(size),
    )
    .map_err(browser_error)?;
    bitmap.close();
    canvas
        .to_data_url_with_type("image/jpeg")
        .map_err(browser_error)
}

/// Reads the canvas pixels as greyscale for `decode_qr`. Shared with the live camera view.
pub(crate) fn gray_pixels(
    ctx: &CanvasRenderingContext2d,
    width: u32,
    height: u32,
) -> Result<GrayImage, ImageError> {
    // Sizes are at most a few thousand pixels here, so the i32 conversion cannot fail in practice.
    let w = i32::try_from(width).unwrap_or(i32::MAX);
    let h = i32::try_from(height).unwrap_or(i32::MAX);
    // `get_image_data` is an unstable web-sys API. Calling it through `Reflect` avoids the global
    // `web_sys_unstable_apis` cfg, which changes other web-sys signatures workspace-wide.
    let args = js_sys::Array::of4(&0.into(), &0.into(), &w.into(), &h.into());
    let method = js_sys::Reflect::get(ctx, &"getImageData".into()).map_err(browser_error)?;
    let method: js_sys::Function = method
        .dyn_into()
        .map_err(|_| ImageError::Browser("getImageData missing".to_string()))?;
    let image_data = method.apply(ctx, &args).map_err(browser_error)?;
    let pixels = js_sys::Reflect::get(&image_data, &"data".into()).map_err(browser_error)?;
    let data = js_sys::Uint8ClampedArray::new(&pixels).to_vec();
    rgba_to_gray(width, height, &data).map_err(|e| ImageError::Browser(e.to_string()))
}

/// A new canvas of the given size and its 2D context. Shared with the live camera view.
pub(crate) fn canvas(
    width: u32,
    height: u32,
) -> Result<(HtmlCanvasElement, CanvasRenderingContext2d), ImageError> {
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or_else(|| ImageError::Browser("no document".to_string()))?;
    let canvas: HtmlCanvasElement = document
        .create_element("canvas")
        .map_err(browser_error)?
        .dyn_into()
        .map_err(|_| ImageError::Browser("canvas element missing".to_string()))?;
    canvas.set_width(width);
    canvas.set_height(height);
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")
        .map_err(browser_error)?
        .ok_or_else(|| ImageError::Browser("no 2d context".to_string()))?
        .dyn_into()
        .map_err(|_| ImageError::Browser("no 2d context".to_string()))?;
    Ok((canvas, ctx))
}

/// Decodes a file into an image bitmap with the browser.
async fn bitmap_from_file(file: &File) -> Result<ImageBitmap, ImageError> {
    let window = web_sys::window().ok_or_else(|| ImageError::Browser("no window".to_string()))?;
    let blob: &Blob = file.as_ref();
    let promise = window
        .create_image_bitmap_with_blob(blob)
        .map_err(|e| ImageError::Unreadable(js_text(&e)))?;
    let value = JsFuture::from(promise)
        .await
        .map_err(|e| ImageError::Unreadable(js_text(&e)))?;
    value
        .dyn_into::<ImageBitmap>()
        .map_err(|_| ImageError::Unreadable("not an image".to_string()))
}

/// Width and height scaled down so the longer side is at most `max`, never below 1.
pub(crate) fn fit_within(width: u32, height: u32, max: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= max || longest == 0 {
        return (width.max(1), height.max(1));
    }
    let scale = f64::from(max) / f64::from(longest);
    let w = (f64::from(width) * scale).round().max(1.0);
    let h = (f64::from(height) * scale).round().max(1.0);
    (w as u32, h as u32)
}

fn browser_error(e: JsValue) -> ImageError {
    ImageError::Browser(js_text(&e))
}

fn js_text(e: &JsValue) -> String {
    e.as_string()
        .or_else(|| js_sys::JSON::stringify(e).ok().and_then(|s| s.as_string()))
        .unwrap_or_else(|| "unknown error".to_string())
}

#[cfg(test)]
mod tests {
    use super::fit_within;

    #[test]
    fn small_images_keep_their_size() {
        assert_eq!(fit_within(800, 600, 1600), (800, 600));
    }

    #[test]
    fn large_images_scale_the_longer_side_to_the_limit() {
        assert_eq!(fit_within(4000, 3000, 1600), (1600, 1200));
        assert_eq!(fit_within(3000, 4000, 1600), (1200, 1600));
    }
}
