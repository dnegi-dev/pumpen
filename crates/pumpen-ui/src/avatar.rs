//! Avatar: a round image, or initials on a color, and a row of avatars to pick from. Generic, no domain words (ADR 0010).

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-avatar {
  position: relative;
  box-sizing: border-box;
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 50%;
  color: var(--pu-on-color);
  font-weight: 700;
  line-height: 1;
  user-select: none;
  -webkit-user-select: none;
  transition: filter var(--pu-ease), opacity var(--pu-ease);
}
.pu-avatar-small { width: 2.5rem; height: 2.5rem; font-size: 1rem; }
.pu-avatar-medium { width: 4rem; height: 4rem; font-size: 1.5rem; }
.pu-avatar-large { width: 6rem; height: 6rem; font-size: 2.25rem; }
.pu-avatar-dimmed {
  filter: grayscale(1);
  opacity: 0.45;
}
.pu-avatar-chips {
  display: flex;
  gap: var(--pu-space-2);
  max-width: 100%;
  overflow-x: auto;
  overscroll-behavior-x: contain;
  padding: var(--pu-space-1);
}
.pu-avatar-chip {
  flex: none;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--pu-space-1);
  min-width: max(48px, 4rem);
  max-width: 9rem;
  padding: var(--pu-space-1);
  border: 0;
  border-radius: var(--pu-radius-m);
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-avatar-chip .pu-avatar {
  margin: var(--pu-space-1);
}
.pu-avatar-chip-selected .pu-avatar {
  box-shadow: 0 0 0 2px var(--pu-bg), 0 0 0 5px var(--pu-accent-text);
}
.pu-avatar-chip-selected {
  font-weight: 700;
}
.pu-avatar-chip:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: -3px;
}
.pu-avatar-chip-name, .pu-avatar-chip-caption {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.pu-avatar-chip-caption {
  font-weight: 400;
  color: var(--pu-muted);
}
.pu-avatar-toggles {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: var(--pu-space-1);
  margin-left: auto;
}
.pu-avatar-toggle {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: var(--pu-touch);
  min-height: var(--pu-touch);
  padding: 0.3125rem;
  border: 0;
  border-radius: 50%;
  background: transparent;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-avatar-toggle-named {
  flex-direction: column;
  gap: var(--pu-space-1);
  border-radius: var(--pu-radius-m);
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-caption);
}
.pu-avatar-toggle[aria-pressed="false"] .pu-avatar {
  opacity: 0.45;
}
.pu-avatar-toggle[aria-pressed="true"] .pu-avatar {
  box-shadow: 0 0 0 2px var(--pu-bg), 0 0 0 5px var(--pu-accent-text);
}
.pu-avatar-toggle:focus-visible {
  outline: 3px solid var(--pu-accent);
}
.pu-avatar-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  pointer-events: none;
  -webkit-user-drag: none;
}
"##;

/// Width and height of an `Avatar`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    /// 40 px.
    Small,
    /// 64 px, the default.
    #[default]
    Medium,
    /// 96 px.
    Large,
}

impl AvatarSize {
    fn class(self) -> &'static str {
        match self {
            AvatarSize::Small => "pu-avatar-small",
            AvatarSize::Medium => "pu-avatar-medium",
            AvatarSize::Large => "pu-avatar-large",
        }
    }
}

/// A round picture. Without `image` it shows `initials` on `color`. With `dimmed` it is greyed out.
#[component]
pub fn Avatar(
    #[prop(default = None)] image: Option<String>,
    #[prop(into)] initials: String,
    #[prop(into)] color: String,
    #[prop(optional)] size: AvatarSize,
    #[prop(optional)] dimmed: bool,
) -> impl IntoView {
    let class = format!("pu-avatar {}", size.class());
    let style = format!("background-color: {color};");
    let content = match image {
        Some(src) => view! { <img class="pu-avatar-img" src=src alt=initials /> }.into_any(),
        None => view! { <span>{initials}</span> }.into_any(),
    };
    view! {
        <div class=class class:pu-avatar-dimmed=dimmed style=style>
            {content}
        </div>
    }
}

/// One entry of `PersonChips`: an avatar with a `name` and a quiet `caption` below.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AvatarChip {
    pub name: String,
    pub caption: String,
    pub initials: String,
    pub color: String,
    pub image: Option<String>,
}

/// A row of avatars to tap; the `selected` one has a ring. It scrolls sideways when it is full.
#[component]
pub fn PersonChips(
    #[prop(into)] chips: Signal<Vec<AvatarChip>>,
    #[prop(into)] selected: Signal<Option<usize>>,
    on_select: Callback<usize>,
) -> impl IntoView {
    // Only the number of chips decides what is built; a caption that counts down changes in
    // place, so a tap is never lost to a rebuilt button.
    let count = Memo::new(move |_| chips.with(Vec::len));
    let items = move || {
        (0..count.get())
            .map(|i| {
                let chip = Memo::new(move |_| chips.with(|c| c.get(i).cloned().unwrap_or_default()));
                let look = Memo::new(move |_| {
                    chip.with(|c| (c.image.clone(), c.initials.clone(), c.color.clone()))
                });
                let is_selected = move || selected.get() == Some(i);
                view! {
                    <button
                        type="button"
                        class="pu-avatar-chip"
                        class:pu-avatar-chip-selected=is_selected
                        aria-pressed=move || is_selected().to_string()
                        on:click=move |_| on_select.run(i)
                    >
                        <span aria-hidden="true">
                            {move || {
                                let (image, initials, color) = look.get();
                                view! { <Avatar image=image initials=initials color=color /> }
                            }}
                        </span>
                        <span class="pu-avatar-chip-name">{move || chip.with(|c| c.name.clone())}</span>
                        <span class="pu-avatar-chip-caption">
                            {move || chip.with(|c| c.caption.clone())}
                        </span>
                    </button>
                }
            })
            .collect_view()
    };
    view! { <div class="pu-avatar-chips">{items}</div> }
}

/// A row of small avatars that are each switched on or off with a tap. The name of a chip is
/// its label for assistive technology; `on` says which are on.
#[component]
pub fn AvatarToggles(
    #[prop(into)] chips: Signal<Vec<AvatarChip>>,
    #[prop(into)] on: Signal<Vec<bool>>,
    on_toggle: Callback<usize>,
    /// Shows each name under its avatar.
    #[prop(optional)]
    named: bool,
) -> impl IntoView {
    // The buttons are built from the chips only, so a tap keeps the focus on its button.
    let items = move || {
        chips
            .get()
            .into_iter()
            .enumerate()
            .map(|(i, chip)| {
                let pressed = move || on.with(|list| list.get(i) == Some(&true)).to_string();
                let shown = named.then(|| chip.name.clone());
                view! {
                    <button
                        type="button"
                        class="pu-avatar-toggle"
                        class:pu-avatar-toggle-named=named
                        aria-label=chip.name
                        aria-pressed=pressed
                        on:click=move |_| on_toggle.run(i)
                    >
                        <span aria-hidden="true">
                            <Avatar
                                image=chip.image
                                initials=chip.initials
                                color=chip.color
                                size=AvatarSize::Small
                            />
                        </span>
                        {shown.map(|name| view! { <span aria-hidden="true">{name}</span> })}
                    </button>
                }
            })
            .collect_view()
    };
    view! { <div class="pu-avatar-toggles">{items}</div> }
}

#[cfg(test)]
mod tests {
    use super::CSS;

    #[test]
    fn chips_scroll_sideways_and_mark_the_selected_one() {
        assert!(CSS.contains("overflow-x: auto"));
        assert!(CSS.contains(".pu-avatar-chip-selected .pu-avatar"));
        assert!(CSS.contains("min-width: max(48px"));
    }
}
