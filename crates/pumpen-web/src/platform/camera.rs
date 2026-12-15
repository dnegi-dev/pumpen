//! Platform adapter `camera`. Owned by task #36.
//!
//! A live view of the rear camera that reads QR codes. Frames are drawn to a canvas, turned into
//! greyscale pixels and decoded in `pumpen-core` (ADR 0007). The stream is released by `stop`
//! and when the session is dropped.
#![allow(dead_code)] // Used by the identify screen (#40), which is not wired yet.

use std::cell::Cell;

use js_sys::{Object, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    CanvasRenderingContext2d, HtmlCanvasElement, HtmlVideoElement, MediaStream,
    MediaStreamConstraints, MediaStreamTrack,
};

use super::image;
use super::zxing::{self, Mode};

/// Pause between two frames: about 8 frames per second.
const FRAME_INTERVAL_MS: i32 = 125;
/// How long `start` waits for the first frame before it gives up.
const START_TIMEOUT_MS: i32 = 3000;
/// Longest side of a frame that is decoded. Smaller is faster; a machine code stays readable.
const SCAN_MAX_SIDE: u32 = 800;
/// `HTMLMediaElement.HAVE_CURRENT_DATA`: a frame can be drawn.
const HAVE_CURRENT_DATA: u16 = 2;

/// The camera could not be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraError {
    /// The user refused camera permission (or the page may not use the camera).
    Denied,
    /// There is no camera, or the browser has no camera API, or the camera is busy.
    NoCamera,
    /// The camera started but no frame arrived in time.
    NoFrames,
}

impl std::fmt::Display for CameraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CameraError::Denied => write!(f, "camera permission was refused"),
            CameraError::NoCamera => write!(f, "no camera is available"),
            CameraError::NoFrames => write!(f, "the camera shows no picture"),
        }
    }
}

impl std::error::Error for CameraError {}

/// A running live scan of the rear camera into a `<video>` element.
///
/// Dropping the session stops the camera.
pub struct ScanSession {
    video: HtmlVideoElement,
    stream: MediaStream,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    stopped: Cell<bool>,
}

impl ScanSession {
    /// Starts the rear camera in `video` and waits until a frame arrives.
    ///
    /// Errors: `Denied` when permission is refused, `NoCamera` when there is no usable camera,
    /// `NoFrames` when no picture arrives within a few seconds. On error the camera is released.
    pub async fn start(video: &HtmlVideoElement) -> Result<ScanSession, CameraError> {
        // Load the ZXing files while the camera opens; the first frame waits for them (#120).
        zxing::preload();
        let window = web_sys::window().ok_or(CameraError::NoCamera)?;
        let devices = window
            .navigator()
            .media_devices()
            .map_err(|_| CameraError::NoCamera)?;
        let promise = devices
            .get_user_media_with_constraints(&rear_camera_constraints())
            .map_err(|_| CameraError::NoCamera)?;
        let stream: MediaStream = JsFuture::from(promise)
            .await
            .map_err(|e| camera_error(&e))?
            .dyn_into()
            .map_err(|_| CameraError::NoCamera)?;
        let (canvas, ctx) = image::canvas(1, 1).map_err(|_| CameraError::NoCamera)?;
        set_media_prop(video, "muted", &JsValue::TRUE);
        set_media_prop(video, "srcObject", &stream);
        // The element has `autoplay`, and it is muted, so the picture starts by itself.
        let session = ScanSession {
            video: video.clone(),
            stream,
            canvas,
            ctx,
            stopped: Cell::new(false),
        };
        let mut waited = 0;
        while !session.has_frame() {
            if waited >= START_TIMEOUT_MS {
                return Err(CameraError::NoFrames);
            }
            sleep_ms(100).await;
            waited += 100;
        }
        Ok(session)
    }

    /// Looks at frames about eight times a second until one holds a QR code, and returns its
    /// text. Returns `None` once `stop` has been called. Waits as long as needed: the caller
    /// decides when to give up, by calling `stop`.
    pub async fn next_code(&self) -> Option<String> {
        loop {
            if self.stopped.get() {
                return None;
            }
            if self.has_frame()
                && let Some(text) = self.decode_current_frame().await
            {
                return Some(text);
            }
            sleep_ms(FRAME_INTERVAL_MS).await;
        }
    }

    /// Stops the camera and releases its stream. Calling it again does nothing.
    pub fn stop(&self) {
        if self.stopped.replace(true) {
            return;
        }
        let tracks = self.stream.get_tracks();
        for track in tracks.iter() {
            if let Ok(track) = track.dyn_into::<MediaStreamTrack>() {
                track.stop();
            }
        }
        set_media_prop(&self.video, "srcObject", &JsValue::NULL);
    }

    fn has_frame(&self) -> bool {
        let ready = Reflect::get(&self.video, &JsValue::from_str("readyState"))
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        !self.stopped.get() && ready >= f64::from(HAVE_CURRENT_DATA) && self.video.video_width() > 0
    }

    async fn decode_current_frame(&self) -> Option<String> {
        let (width, height) = image::fit_within(
            self.video.video_width(),
            self.video.video_height(),
            SCAN_MAX_SIDE,
        );
        if self.canvas.width() != width || self.canvas.height() != height {
            self.canvas.set_width(width);
            self.canvas.set_height(height);
        }
        self.ctx
            .draw_image_with_html_video_element_and_dw_and_dh(
                &self.video,
                0.0,
                0.0,
                f64::from(width),
                f64::from(height),
            )
            .ok()?;
        let frame = image::rgba_frame(&self.ctx, width, height).ok()?;
        zxing::decode(&frame, Mode::Live).await
    }
}

impl Drop for ScanSession {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The rear camera, without audio: `{ video: { facingMode: { ideal: "environment" } }, audio: false }`.
fn rear_camera_constraints() -> MediaStreamConstraints {
    let facing = Object::new();
    set_prop(&facing, "ideal", &JsValue::from_str("environment"));
    let video = Object::new();
    set_prop(&video, "facingMode", &facing);
    let constraints = MediaStreamConstraints::new();
    constraints.set_video(&video);
    constraints.set_audio(&JsValue::FALSE);
    constraints
}

fn set_prop(target: &Object, key: &str, value: &JsValue) {
    let _ = Reflect::set(target, &JsValue::from_str(key), value);
}

/// Sets a property of the media element (`muted`, `srcObject`).
///
/// These are `HTMLMediaElement` members. Their web-sys methods sit behind a feature this crate
/// does not enable, and `pumpen-web/Cargo.toml` is not this task's file, so they are set through
/// `Reflect`. See the Deviations section of the task spec.
fn set_media_prop(video: &HtmlVideoElement, key: &str, value: &JsValue) {
    let _ = Reflect::set(video, &JsValue::from_str(key), value);
}

/// Maps the browser's `DOMException.name` of a failed `getUserMedia` to a `CameraError`.
fn camera_error(e: &JsValue) -> CameraError {
    let name = Reflect::get(e, &JsValue::from_str("name"))
        .ok()
        .and_then(|n| n.as_string())
        .unwrap_or_default();
    match name.as_str() {
        "NotAllowedError" | "SecurityError" => CameraError::Denied,
        _ => CameraError::NoCamera,
    }
}

/// Waits for `ms` milliseconds.
async fn sleep_ms(ms: i32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let promise = Promise::new(&mut |resolve, _reject| {
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = JsFuture::from(promise).await;
}
