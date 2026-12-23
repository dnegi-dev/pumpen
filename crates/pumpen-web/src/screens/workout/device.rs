//! What the workout asks of the phone: vibration, the two beeps and the screen wake lock.

/// Moves the phone briefly where the browser allows it (Android), nothing elsewhere.
pub(super) fn vibrate() {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return;
    };
    let navigator = window.navigator();
    if let Ok(f) = js_sys::Reflect::get(&navigator, &"vibrate".into())
        && let Ok(f) = f.dyn_into::<js_sys::Function>()
    {
        let _ = f.call1(&navigator, &wasm_bindgen::JsValue::from_f64(200.0));
    }
}

thread_local! {
    /// The audio context of the screen, created by the first Start or Stop (a user action).
    static AUDIO: std::cell::RefCell<Option<wasm_bindgen::JsValue>> =
        const { std::cell::RefCell::new(None) };
    /// The screen wake lock the screen holds, if any.
    static WAKE: std::cell::RefCell<Option<wasm_bindgen::JsValue>> =
        const { std::cell::RefCell::new(None) };
    /// Whether the screen wants the wake lock; a request that comes back late checks it.
    static WAKE_WANTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A property of a JavaScript object, `None` when it is missing.
fn js_get(object: &wasm_bindgen::JsValue, key: &str) -> Option<wasm_bindgen::JsValue> {
    js_sys::Reflect::get(object, &key.into())
        .ok()
        .filter(|v| !v.is_undefined() && !v.is_null())
}

/// Calls a method of a JavaScript object; `None` when it is missing or throws.
fn js_call(
    object: &wasm_bindgen::JsValue,
    name: &str,
    args: &[wasm_bindgen::JsValue],
) -> Option<wasm_bindgen::JsValue> {
    use wasm_bindgen::JsCast;
    let function: js_sys::Function = js_get(object, name)?.dyn_into().ok()?;
    let list = js_sys::Array::new();
    for arg in args {
        list.push(arg);
    }
    function.apply(object, &list).ok()
}

fn page_hidden() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .is_some_and(|d| d.hidden())
}

/// Creates and resumes the audio context. Browsers allow it only after a user action, so the
/// screen calls it in the first Start or Stop.
pub(super) fn audio_unlock() {
    use wasm_bindgen::{JsCast, JsValue};
    fn create() -> Option<JsValue> {
        let window: JsValue = web_sys::window()?.into();
        let ctor =
            js_get(&window, "AudioContext").or_else(|| js_get(&window, "webkitAudioContext"))?;
        let ctor: js_sys::Function = ctor.dyn_into().ok()?;
        js_sys::Reflect::construct(&ctor, &js_sys::Array::new()).ok()
    }
    AUDIO.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = create();
        }
        if let Some(context) = slot.as_ref() {
            js_call(context, "resume", &[]);
        }
    });
}

/// Two short beeps (880 Hz, 150 ms each, 100 ms apart), only while the page is visible.
pub(super) fn beep() {
    use wasm_bindgen::JsValue;
    fn play(context: &JsValue) -> Option<()> {
        let now = js_get(context, "currentTime")?.as_f64()?;
        let destination = js_get(context, "destination")?;
        for i in 0..2 {
            let start = now + f64::from(i) * 0.25;
            let oscillator = js_call(context, "createOscillator", &[])?;
            let gain = js_call(context, "createGain", &[])?;
            js_sys::Reflect::set(
                &js_get(&oscillator, "frequency")?,
                &"value".into(),
                &880.0.into(),
            )
            .ok()?;
            js_sys::Reflect::set(&js_get(&gain, "gain")?, &"value".into(), &0.2.into()).ok()?;
            js_call(&oscillator, "connect", std::slice::from_ref(&gain))?;
            js_call(&gain, "connect", std::slice::from_ref(&destination))?;
            js_call(&oscillator, "start", &[start.into()])?;
            js_call(&oscillator, "stop", &[(start + 0.15).into()])?;
        }
        Some(())
    }
    if page_hidden() {
        return;
    }
    AUDIO.with(|slot| {
        if let Some(context) = slot.borrow().as_ref() {
            play(context);
        }
    });
}

/// Asks for the screen wake lock where the browser has one. Errors are ignored.
pub(super) fn wake_lock_request() {
    use wasm_bindgen::{JsCast, JsValue};
    WAKE_WANTED.with(|w| w.set(true));
    let held = WAKE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|s| js_get(s, "released").and_then(|v| v.as_bool()) == Some(false))
    });
    if held || page_hidden() {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let navigator: JsValue = window.navigator().into();
    let Some(lock) = js_get(&navigator, "wakeLock") else {
        return;
    };
    let Some(promise) = js_call(&lock, "request", &["screen".into()])
        .and_then(|p| p.dyn_into::<js_sys::Promise>().ok())
    else {
        return;
    };
    wasm_bindgen_futures::spawn_local(async move {
        let Ok(sentinel) = wasm_bindgen_futures::JsFuture::from(promise).await else {
            return;
        };
        let wanted = WAKE_WANTED.with(|w| w.get());
        let kept = WAKE.with(|slot| {
            let mut slot = slot.borrow_mut();
            let held = slot
                .as_ref()
                .is_some_and(|s| js_get(s, "released").and_then(|v| v.as_bool()) == Some(false));
            if wanted && !held {
                *slot = Some(sentinel.clone());
                true
            } else {
                false
            }
        });
        if !kept {
            js_call(&sentinel, "release", &[]);
        }
    });
}

/// Lets the screen sleep again.
pub(super) fn wake_lock_release() {
    WAKE_WANTED.with(|w| w.set(false));
    if let Some(sentinel) = WAKE.with(|slot| slot.borrow_mut().take()) {
        js_call(&sentinel, "release", &[]);
    }
}

/// Takes over a value that is still being typed: leaving the field commits it.
pub(crate) fn commit_typing() {
    let field = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.active_element())
        .filter(|e| e.tag_name() == "INPUT");
    if let Some(field) = field {
        js_call(field.as_ref(), "blur", &[]);
    }
}

/// Where the screen remembers the place of a workout across reloads.
const PLACE_KEY: &str = "pumpen.place";

fn local_storage() -> Option<wasm_bindgen::JsValue> {
    js_get(web_sys::window()?.as_ref(), "localStorage")
}

/// Keeps the text of the place of the running workout; errors are ignored.
pub(super) fn keep_place(text: &str) {
    if let Some(storage) = local_storage() {
        js_call(&storage, "setItem", &[PLACE_KEY.into(), text.into()]);
    }
}

/// Forgets the remembered place, for when its workout is deleted.
pub(crate) fn forget_place() {
    if let Some(storage) = local_storage() {
        js_call(&storage, "removeItem", &[PLACE_KEY.into()]);
    }
}

pub(super) fn kept_place() -> String {
    local_storage()
        .and_then(|s| js_call(&s, "getItem", &[PLACE_KEY.into()]))
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}
