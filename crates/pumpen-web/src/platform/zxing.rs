//! Platform adapter `zxing` (task #120).
//!
//! Reads QR codes with `zxing-wasm` (ZXing-C++), which finds light-on-dark, rotated and Micro-QR
//! codes that `rqrr` misses. The library is vendored under `assets/zxing/`, copied by Trunk,
//! loaded on the first scan and cached by the service worker, so it works with no network. When
//! it cannot be loaded, `decode` falls back to the `rqrr` decoder in `pumpen-core`. The decoder
//! choice lives only here: the camera and photo adapters call `decode`.

use std::cell::RefCell;
use std::future::Future;
use std::pin::pin;
use std::task::Poll;
use std::time::Duration;

use js_sys::{Array, Function, Object, Promise, Reflect, Uint8ClampedArray};
use pumpen_core::qr::{decode_qr, rgba_to_gray};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, future_to_promise, spawn_local};

/// The ZXing script, relative to the page. It defines the global `ZXingWASM`.
const SCRIPT_PATH: &str = "zxing/zxing_reader.iife.js";
/// Folder of the wasm file, relative to the page. `locateFile` maps the library's file name to it.
const WASM_DIR: &str = "zxing/";

/// Time limit for loading the script and preparing the wasm.
const LOAD_LIMIT: Duration = Duration::from_secs(5);
/// Time limit for one `readBarcodes` call on a live frame.
const LIVE_LIMIT: Duration = Duration::from_secs(3);
/// Time limit for one `readBarcodes` call on a photo.
const PHOTO_LIMIT: Duration = Duration::from_secs(10);

/// Which reader does the work, for the caption in the scan steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Zxing,
    Basic,
}

impl Engine {
    /// The caption text that names the reader.
    pub fn caption(self) -> &'static str {
        match self {
            Engine::Zxing => "Reader: ZXing",
            Engine::Basic => "Reader: basic (ZXing could not start)",
        }
    }
}

/// Waits for the work, but at most `limit`; on a timeout it returns `on_timeout`. `sleep` makes
/// the timer future for a duration, so the browser and the tests each bring their own clock.
pub async fn with_limit<T, S: Future<Output = ()>>(
    work: impl Future<Output = T>,
    limit: Duration,
    sleep: impl FnOnce(Duration) -> S,
    on_timeout: T,
) -> T {
    let mut work = pin!(work);
    let mut timer = pin!(sleep(limit));
    let mut on_timeout = Some(on_timeout);
    std::future::poll_fn(|cx| {
        if let Poll::Ready(value) = work.as_mut().poll(cx) {
            return Poll::Ready(value);
        }
        if timer.as_mut().poll(cx).is_ready()
            && let Some(value) = on_timeout.take()
        {
            return Poll::Ready(value);
        }
        Poll::Pending
    })
    .await
}

/// A timer on the browser clock.
async fn sleep(limit: Duration) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let ms = i32::try_from(limit.as_millis()).unwrap_or(i32::MAX);
    let promise = Promise::new(&mut |resolve, _reject| {
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = JsFuture::from(promise).await;
}

/// Writes a short reason to the console, so a remote debugging session can read it.
fn log_reason(reason: &str) {
    web_sys::console::warn_1(&format!("zxing: {reason}; using the basic reader").into());
}

/// What the pixels come from: a still photo is read slowly and thoroughly, a live frame fast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Photo,
    Live,
}

/// RGBA pixels of one photo or video frame, as the canvas gives them.
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

thread_local! {
    /// The one load of the library, shared by every caller. Resolves to `true` when ready and to
    /// `false` when the files could not be loaded; it never rejects, and a failure is kept until
    /// the page is reloaded.
    static LOADING: RefCell<Option<Promise>> = const { RefCell::new(None) };
}

/// Starts loading the library in the background. Safe to call often; the live view calls it when
/// it starts so the files arrive while the camera opens.
pub fn preload() {
    spawn_local(async {
        load().await;
    });
}

/// Waits for the load to finish and names the reader that will run.
pub async fn engine() -> Engine {
    if load().await {
        Engine::Zxing
    } else {
        Engine::Basic
    }
}

/// Decodes the first QR code in the frame and returns its text, trimmed.
///
/// Tries ZXing first (`QRCode` and `MicroQRCode`, inverted and rotated codes included). If the
/// library cannot load or fails, the `rqrr` decoder reads the frame as it is and then inverted.
/// Returns `None` when no code with text is found.
pub async fn decode(frame: &Frame, mode: Mode) -> Option<String> {
    if load().await
        && let Some(result) = read_with_zxing(frame, mode).await
    {
        return result;
    }
    let gray = rgba_to_gray(frame.width, frame.height, &frame.rgba).ok()?;
    decode_qr(&gray)
}

/// Waits for the library. `true` when it is ready to read.
async fn load() -> bool {
    let promise = LOADING.with(|slot| {
        slot.borrow_mut()
            .get_or_insert_with(|| {
                future_to_promise(async {
                    let ok = with_limit(load_once(), LOAD_LIMIT, sleep, Err("timeout")).await;
                    if let Err(reason) = ok {
                        log_reason(reason);
                    }
                    Ok(JsValue::from_bool(ok.is_ok()))
                })
            })
            .clone()
    });
    JsFuture::from(promise)
        .await
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

async fn load_once() -> Result<(), &'static str> {
    let global = js_sys::global();
    if !has_zxing(&global) && !load_script().await {
        return Err("script error");
    }
    let Some(zxing) = Reflect::get(&global, &"ZXingWASM".into())
        .ok()
        .filter(|v| v.is_object())
    else {
        return Err("script error");
    };
    // `locateFile` points the library at the vendored wasm file instead of its default CDN
    // address. `fireImmediately` starts compiling the wasm now and returns a promise.
    let locate = Closure::<dyn Fn(String) -> String>::new(|name: String| wasm_url(&name));
    let overrides = Object::new();
    let _ = Reflect::set(&overrides, &"locateFile".into(), locate.as_ref());
    locate.forget();
    let options = Object::new();
    let _ = Reflect::set(&options, &"overrides".into(), &overrides);
    let _ = Reflect::set(&options, &"fireImmediately".into(), &JsValue::TRUE);
    let Some(prepare) = function(&zxing, "prepareZXingModule") else {
        return Err("script error");
    };
    match prepare.call1(&zxing, &options) {
        Ok(promise) => JsFuture::from(Promise::from(promise))
            .await
            .map(|_| ())
            .map_err(|_| "wasm error"),
        Err(_) => Err("wasm error"),
    }
}

fn has_zxing(global: &JsValue) -> bool {
    Reflect::get(global, &"ZXingWASM".into()).is_ok_and(|v| v.is_object())
}

/// Adds the `<script>` and waits until it ran. `false` when it could not be loaded.
async fn load_script() -> bool {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Ok(script) = document.create_element("script") else {
        return false;
    };
    let _ = script.set_attribute("src", SCRIPT_PATH);
    let _ = script.set_attribute("async", "");
    let promise = Promise::new(&mut |resolve, _reject| {
        let on_load = Closure::once_into_js({
            let resolve = resolve.clone();
            move || {
                let _ = resolve.call1(&JsValue::NULL, &JsValue::TRUE);
            }
        });
        let on_error = Closure::once_into_js(move || {
            let _ = resolve.call1(&JsValue::NULL, &JsValue::FALSE);
        });
        let _ = Reflect::set(&script, &"onload".into(), &on_load);
        let _ = Reflect::set(&script, &"onerror".into(), &on_error);
    });
    let Some(body) = document.body() else {
        return false;
    };
    if body.append_child(&script).is_err() {
        return false;
    }
    JsFuture::from(promise)
        .await
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

/// Absolute URL of a vendored library file, relative to the page.
fn wasm_url(name: &str) -> String {
    let relative = format!("{WASM_DIR}{name}");
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.base_uri().ok().flatten())
        .and_then(|base| web_sys::Url::new_with_base(&relative, &base).ok())
        .map_or(relative, |url| url.href())
}

/// Runs `readBarcodes`. `None` when the library failed (the caller falls back); `Some(None)` when
/// it ran and found no code.
async fn read_with_zxing(frame: &Frame, mode: Mode) -> Option<Option<String>> {
    let zxing = Reflect::get(&js_sys::global(), &"ZXingWASM".into()).ok()?;
    let read = function(&zxing, "readBarcodes")?;
    let image = Object::new();
    let _ = Reflect::set(&image, &"width".into(), &frame.width.into());
    let _ = Reflect::set(&image, &"height".into(), &frame.height.into());
    let _ = Reflect::set(
        &image,
        &"data".into(),
        &Uint8ClampedArray::from(frame.rgba.as_slice()),
    );
    let promise = read.call2(&zxing, &image, &reader_options(mode)).ok()?;
    let limit = if mode == Mode::Photo {
        PHOTO_LIMIT
    } else {
        LIVE_LIMIT
    };
    let read = async {
        JsFuture::from(Promise::from(promise))
            .await
            .map_err(|_| "read error")
    };
    let results = match with_limit(read, limit, sleep, Err("read timeout")).await {
        Ok(results) => results,
        Err(reason) => {
            log_reason(reason);
            return None;
        }
    };
    let results: Array = results.dyn_into().ok()?;
    let text = results.iter().find_map(|item| {
        let text = Reflect::get(&item, &"text".into()).ok()?.as_string()?;
        let trimmed = text.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    });
    Some(text)
}

fn reader_options(mode: Mode) -> Object {
    let options = Object::new();
    let formats = Array::of2(&"QRCode".into(), &"MicroQRCode".into());
    let _ = Reflect::set(&options, &"formats".into(), &formats);
    let thorough = mode == Mode::Photo;
    let _ = Reflect::set(&options, &"tryHarder".into(), &thorough.into());
    let _ = Reflect::set(&options, &"tryRotate".into(), &JsValue::TRUE);
    let _ = Reflect::set(&options, &"tryInvert".into(), &JsValue::TRUE);
    let _ = Reflect::set(&options, &"tryDownscale".into(), &thorough.into());
    let _ = Reflect::set(&options, &"maxNumberOfSymbols".into(), &1.into());
    options
}

fn function(target: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(target, &name.into()).ok()?.dyn_into().ok()
}

#[cfg(test)]
mod tests {
    use super::{Engine, with_limit};
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};
    use std::time::{Duration, Instant};

    struct Flag(std::thread::Thread);
    impl Wake for Flag {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on<T>(fut: impl std::future::Future<Output = T>) -> T {
        let mut fut = std::pin::pin!(fut);
        let waker = Waker::from(Arc::new(Flag(std::thread::current())));
        let mut cx = Context::from_waker(&waker);
        loop {
            if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
                return v;
            }
            std::thread::park_timeout(Duration::from_millis(5));
        }
    }

    /// A timer on a real clock: ready once the duration has passed.
    fn clock(limit: Duration) -> impl std::future::Future<Output = ()> {
        let end = Instant::now() + limit;
        std::future::poll_fn(move |cx| {
            if Instant::now() >= end {
                Poll::Ready(())
            } else {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        })
    }

    #[test]
    fn a_promise_that_never_settles_returns_the_failure_value_after_the_limit() {
        let start = Instant::now();
        let out = block_on(with_limit(
            std::future::pending::<&str>(),
            Duration::from_millis(60),
            clock,
            "failed",
        ));
        assert_eq!(out, "failed");
        assert!(start.elapsed() >= Duration::from_millis(60));
    }

    #[test]
    fn work_that_finishes_in_time_keeps_its_value() {
        let out = block_on(with_limit(async { 7 }, Duration::from_secs(5), clock, 0));
        assert_eq!(out, 7);
    }

    #[test]
    fn the_caption_names_the_reader() {
        assert_eq!(Engine::Zxing.caption(), "Reader: ZXing");
        assert!(Engine::Basic.caption().contains("basic"));
    }

    use sha2::{Digest, Sha256};

    fn sha256_hex(bytes: &[u8]) -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    }

    const README: &str = include_str!("../../assets/zxing/README.md");

    /// The vendored files must be the pinned package bytes, and the README must say so.
    #[test]
    fn vendored_files_match_the_readme_hashes() {
        let files: [(&str, &[u8]); 3] = [
            (
                "zxing_reader.iife.js",
                include_bytes!("../../assets/zxing/zxing_reader.iife.js"),
            ),
            (
                "zxing_reader.wasm",
                include_bytes!("../../assets/zxing/zxing_reader.wasm"),
            ),
            ("LICENSE", include_bytes!("../../assets/zxing/LICENSE")),
        ];
        for (name, bytes) in files {
            let hash = sha256_hex(bytes);
            let row = README
                .lines()
                .find(|l| l.starts_with(&format!("| `{name}`")))
                .unwrap_or_else(|| panic!("README has no row for {name}"));
            assert!(
                row.contains(&hash),
                "{name}: README hash differs from {hash}"
            );
        }
    }

    #[test]
    fn readme_names_the_version_and_license() {
        assert!(README.contains("| Version | 3.1.9 |"));
        assert!(README.contains("| License | MIT"));
        assert!(README.contains("zxing-wasm-3.1.9.tgz"));
    }
}
