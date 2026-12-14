//! Motion: screen transition, press feedback and entrance animations. Generic, no domain words
//! (ADR 0010).
//!
//! The CSS here is additive: it targets classes that other modules define (`.pu-button`,
//! `.pu-list-item`, `.pu-dialog`, `.pu-banner`) and sits entirely inside
//! `prefers-reduced-motion: no-preference`, so people who switch motion off get immediate changes.
//! Motion never moves a touch target away from the finger and never delays a gesture: only the
//! incoming screen animates, and it is interactive from the first frame.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Which way a screen change moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slide {
    /// The new screen comes in from the right.
    Forward,
    /// The new screen comes in from the left.
    Back,
    /// The new screen fades in without sliding.
    None,
}

/// Whether screen changes move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Screens slide (a replace fades).
    #[default]
    Slide,
    /// Screens change at once.
    Off,
}

/// Where the two layers of a slide start and end, as CSS lengths: the table that says which side
/// a screen comes from. Change one line to flip a side. Returns `(new screen starts at, old
/// screen ends at)`; `None` for a change that does not slide.
const fn offsets(slide: Slide) -> Option<(&'static str, &'static str)> {
    match slide {
        // Next: the old screen leaves to the left, the new one comes from the right.
        Slide::Forward => Some(("100%", "-100%")),
        // Back: the earlier screen comes from the left, the current one leaves to the right.
        Slide::Back => Some(("-100%", "100%")),
        Slide::None => None,
    }
}

/// One screen change: its direction and a counter that grows with every change, so two changes in
/// the same direction still play the animation again. Counter `0` is the first screen: no animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Change {
    pub slide: Slide,
    pub count: u32,
}

impl Change {
    /// The state before any change.
    pub const INITIAL: Change = Change {
        slide: Slide::None,
        count: 0,
    };

    /// The change that follows this one.
    pub fn next(self, slide: Slide) -> Change {
        Change {
            slide,
            count: self.count.wrapping_add(1).max(1),
        }
    }

    /// The classes of the moving element. The two keyframes alternate with the counter, because
    /// a changed `animation-name` is what restarts a running animation.
    fn class(self) -> String {
        if self.count == 0 {
            return "pu-transition".to_string();
        }
        let direction = match self.slide {
            Slide::Forward => "pu-transition-slide pu-transition-forward",
            Slide::Back => "pu-transition-slide pu-transition-back",
            Slide::None => "pu-transition-fade",
        };
        let phase = if self.count.is_multiple_of(2) {
            "b"
        } else {
            "a"
        };
        format!("pu-transition {direction} pu-transition-{phase}")
    }
}

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
:root {
  --pu-motion-screen: 250ms;
  --pu-motion-enter: 200ms;
  --pu-motion-press: 80ms;
  --pu-motion-curve: cubic-bezier(0.2, 0, 0, 1);
}
.pu-transition-stage {
  position: relative;
  overflow-x: clip;
}
.pu-transition-moving {
  overflow: clip;
}
.pu-transition-old {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  pointer-events: none;
}
@media (prefers-reduced-motion: no-preference) {
  @keyframes pu-screen-a {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes pu-screen-b {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes pu-slide-a {
    from { transform: translateX(var(--pu-slide-from)); }
    to { transform: none; }
  }
  @keyframes pu-slide-b {
    from { transform: translateX(var(--pu-slide-from)); }
    to { transform: none; }
  }
  @keyframes pu-slide-out {
    from { transform: none; }
    to { transform: translateX(var(--pu-slide-to)); }
  }
  .pu-transition-a {
    animation: pu-screen-a var(--pu-motion-screen) var(--pu-motion-curve) backwards;
  }
  .pu-transition-b {
    animation: pu-screen-b var(--pu-motion-screen) var(--pu-motion-curve) backwards;
  }
  .pu-transition-slide.pu-transition-a { animation-name: pu-slide-a; }
  .pu-transition-slide.pu-transition-b { animation-name: pu-slide-b; }
  .pu-transition-old {
    animation: pu-slide-out var(--pu-motion-screen) var(--pu-motion-curve) forwards;
  }

  .pu-button, .pu-list-item {
    transition: transform var(--pu-motion-press) ease-out, filter var(--pu-motion-press) ease-out,
      background-color var(--pu-motion-press) ease-out;
  }
  .pu-button:active:not(:disabled) {
    transform: scale(0.96);
    filter: brightness(1.18);
  }
  .pu-list-item:active {
    transform: scale(0.985);
    background: var(--pu-accent-tint);
  }

  @keyframes pu-dialog-rise {
    from { opacity: 0; transform: translateY(16px) scale(0.98); }
    to { opacity: 1; transform: none; }
  }
  @keyframes pu-layer-fade {
    from { opacity: 0; }
    to { opacity: 1; }
  }
  @keyframes pu-banner-slide {
    from { opacity: 0; transform: translateY(-16px); }
    to { opacity: 1; transform: none; }
  }
  .pu-dialog-layer {
    animation: pu-layer-fade var(--pu-motion-enter) ease-out backwards;
  }
  .pu-dialog {
    animation: pu-dialog-rise var(--pu-motion-enter) var(--pu-motion-curve) backwards;
  }
  .pu-banner {
    animation: pu-banner-slide var(--pu-motion-enter) var(--pu-motion-curve) backwards;
  }
}
"##;

/// A little longer than the animation, so the copy goes after its last frame.
const MOVE_MS: u64 = 300;

/// True when the person asked the system for less motion.
fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|q| q.matches())
}

/// Wraps the current screen and moves it whenever `change` does. With `Mode::Slide` a forward or
/// back change keeps a frozen copy of the old screen (a clone of its last DOM, without
/// listeners, so nothing starts twice) next to the live new one; both slide, and the copy is
/// removed when the move ends. The new screen takes touches from the first frame; the copy takes
/// none. A replace fades the new screen. `Mode::Off` and reduced motion change at once.
#[component]
pub fn Transition(
    /// The latest screen change.
    #[prop(into)]
    change: Signal<Change>,
    /// Whether screens move.
    #[prop(into, default = Signal::stored(Mode::Slide))]
    mode: Signal<Mode>,
    children: Children,
) -> impl IntoView {
    let stage = NodeRef::<leptos::html::Div>::new();
    let live = NodeRef::<leptos::html::Div>::new();
    let moving = RwSignal::new(false);
    let change_now = move || change.try_get_untracked();
    let copy_slot = StoredValue::<Option<web_sys::Element>, LocalStorage>::new_local(None);
    // Runs before the screen's own update, because `change` is set first: the DOM still shows the
    // screen that is about to leave.
    Effect::new(move |_| {
        let change = change.get();
        let (Some(stage), Some(live)) = (stage.get_untracked(), live.get_untracked()) else {
            return;
        };
        if let Some(old) = copy_slot.try_update_value(Option::take).flatten() {
            old.remove();
        }
        let slides = offsets(change.slide);
        if change.count == 0 || mode.get_untracked() == Mode::Off || reduced_motion() {
            moving.set(false);
            return;
        }
        let Some((_, out_to)) = slides else {
            moving.set(false);
            return;
        };
        let Ok(copy) = live.clone_node_with_deep(true) else {
            return;
        };
        let Ok(copy) = copy.dyn_into::<web_sys::Element>() else {
            return;
        };
        copy.set_class_name("pu-transition-old");
        let _ = copy.set_attribute("style", &format!("--pu-slide-to: {out_to}"));
        let _ = copy.set_attribute("aria-hidden", "true");
        let _ = copy.set_attribute("inert", "");
        let _ = stage.insert_before(&copy, Some(&live));
        moving.set(true);
        copy_slot.set_value(Some(copy.clone()));
        let count = change.count;
        set_timeout(
            move || {
                copy.remove();
                if change_now().is_some_and(|c| c.count == count) {
                    moving.set(false);
                }
            },
            std::time::Duration::from_millis(MOVE_MS),
        );
    });
    let live_style = move || {
        let c = change.get();
        match (mode.get(), offsets(c.slide)) {
            (Mode::Slide, Some((from, _))) => format!("--pu-slide-from: {from}"),
            _ => String::new(),
        }
    };
    let live_class = move || {
        if mode.get() == Mode::Off {
            "pu-transition".to_string()
        } else {
            change.get().class()
        }
    };
    view! {
        <div class="pu-transition-stage" class:pu-transition-moving=move || moving.get() node_ref=stage>
            <div class=live_class style=live_style node_ref=live>{children()}</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_screen_has_no_animation_class() {
        assert_eq!(Change::INITIAL.class(), "pu-transition");
    }

    #[test]
    fn classes_follow_direction_and_alternate() {
        let a = Change::INITIAL.next(Slide::Forward);
        let b = a.next(Slide::Forward);
        assert!(a.class().contains("pu-transition-forward"));
        assert_ne!(a.class(), b.class());
        assert!(a.next(Slide::Back).class().contains("pu-transition-back"));
        assert!(a.next(Slide::None).class().contains("pu-transition-fade"));
    }

    #[test]
    fn slide_sides_mirror_each_other() {
        let (forward_in, forward_out) = offsets(Slide::Forward).unwrap();
        let (back_in, back_out) = offsets(Slide::Back).unwrap();
        assert_eq!((forward_in, forward_out), ("100%", "-100%"));
        assert_eq!((back_in, back_out), (forward_out, forward_in));
        assert_eq!(offsets(Slide::None), None);
    }

    #[test]
    fn css_is_inside_the_reduced_motion_guard() {
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        for rule in [
            ".pu-button:active",
            "@keyframes",
            ".pu-dialog {",
            ".pu-banner {",
        ] {
            assert!(CSS.find(rule).unwrap() > guard, "{rule}");
        }
        assert!(!CSS[..guard].contains("animation"));
    }
}
