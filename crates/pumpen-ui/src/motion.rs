//! Motion: screen transition, press feedback and entrance animations. Generic, no domain words
//! (ADR 0010).
//!
//! The CSS here is additive: it targets classes that other modules define (`.pu-button`,
//! `.pu-list-item`, `.pu-dialog`, `.pu-banner`) and sits entirely inside
//! `prefers-reduced-motion: no-preference`, so people who switch motion off get immediate changes.
//! Motion never moves a touch target away from the finger and never delays a gesture: only the
//! incoming screen animates, and it is interactive from the first frame.

use leptos::prelude::*;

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
            Slide::Forward => "pu-transition-forward",
            Slide::Back => "pu-transition-back",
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
  --pu-motion-screen: 220ms;
  --pu-motion-enter: 200ms;
  --pu-motion-press: 80ms;
  --pu-motion-curve: cubic-bezier(0.2, 0, 0, 1);
  --pu-motion-shift: 28px;
}
.pu-transition-stage {
  overflow-x: clip;
}
@media (prefers-reduced-motion: no-preference) {
  @keyframes pu-screen-a {
    from { opacity: 0; transform: translateX(var(--pu-motion-from, 0)); }
    to { opacity: 1; transform: none; }
  }
  @keyframes pu-screen-b {
    from { opacity: 0; transform: translateX(var(--pu-motion-from, 0)); }
    to { opacity: 1; transform: none; }
  }
  .pu-transition-forward { --pu-motion-from: var(--pu-motion-shift); }
  .pu-transition-back { --pu-motion-from: calc(-1 * var(--pu-motion-shift)); }
  .pu-transition-fade { --pu-motion-from: 0px; }
  .pu-transition-a {
    animation: pu-screen-a var(--pu-motion-screen) var(--pu-motion-curve) backwards;
  }
  .pu-transition-b {
    animation: pu-screen-b var(--pu-motion-screen) var(--pu-motion-curve) backwards;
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

/// Wraps the current screen and plays a short slide-and-fade whenever `change` does. The old
/// screen is replaced at once, so it is never in the DOM during the animation, and the new one
/// takes touches from the first frame.
#[component]
pub fn Transition(
    /// The latest screen change.
    #[prop(into)]
    change: Signal<Change>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="pu-transition-stage">
            <div class=move || change.get().class()>{children()}</div>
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
