//! Icons and tiles: a small inline-SVG icon set, and a grid of large tappable tiles.
//! Generic, no domain words (ADR 0010). Icons are drawn with `currentColor`, so they follow the theme.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-icon {
  flex: none;
  display: inline-block;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.75;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.pu-icon-small { width: 1.25rem; height: 1.25rem; }
.pu-icon-medium { width: 1.75rem; height: 1.75rem; }
.pu-icon-large { width: 3rem; height: 3rem; }
.pu-tile-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 150px), 1fr));
  gap: var(--pu-gap-m);
  margin: 0;
  padding: 0;
  list-style: none;
}
.pu-tile-item {
  display: flex;
  min-width: 0;
}
.pu-tile-item-wide {
  grid-column: 1 / -1;
}
.pu-tile {
  box-sizing: border-box;
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--pu-space-3);
  min-height: 6rem;
  padding: var(--pu-space-4);
  border: 1px solid var(--pu-border);
  border-radius: var(--pu-radius-l);
  background: var(--pu-surface);
  color: var(--pu-fg);
  box-shadow: var(--pu-shadow-1);
  font: inherit;
  font-size: var(--pu-text-body);
  font-weight: 600;
  line-height: var(--pu-leading-body);
  text-align: center;
  cursor: pointer;
  -webkit-tap-highlight-color: transparent;
}
.pu-tile .pu-icon {
  color: var(--pu-accent-text);
}
.pu-tile:active {
  background: var(--pu-surface-raised);
  transform: scale(0.98);
}
.pu-tile:focus-visible {
  outline: 3px solid var(--pu-outline);
  outline-offset: 2px;
}
.pu-tile-wide {
  min-height: 8.75rem;
  background: var(--pu-primary);
  border-color: transparent;
  color: var(--pu-primary-fg);
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
}
.pu-tile-wide .pu-icon {
  color: var(--pu-primary-fg);
}
.pu-tile-wide:active {
  background: var(--pu-primary);
  filter: brightness(0.92);
}
"##;

/// The shape of an `Icon`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconName {
    /// A bar with weights at both ends.
    Dumbbell,
    /// Four corner marks with a line through the middle.
    Scan,
    /// Three bulleted lines.
    List,
    /// A box with a lid.
    Archive,
    /// A plus sign.
    Plus,
    /// A check mark.
    Check,
    /// An arrow head pointing left.
    Back,
    /// A camera body with a lens.
    Camera,
    /// A gear wheel.
    Gear,
}

impl IconName {
    /// The SVG path data of the icon, on a 24 by 24 grid.
    pub fn path(self) -> &'static str {
        match self {
            IconName::Dumbbell => "M6.5 6.5v11M17.5 6.5v11M3.5 9v6M20.5 9v6M6.5 12h11",
            IconName::Scan => {
                "M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M4 12h16"
            }
            IconName::List => "M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01",
            IconName::Archive => "M3 5h18v4H3zM5 9v10h14V9M10 13h4",
            IconName::Plus => "M12 5v14M5 12h14",
            IconName::Check => "M5 12.5l4.5 4.5L19 7.5",
            IconName::Back => "M15 5l-7 7 7 7",
            IconName::Gear => {
                "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"
            }
            IconName::Camera => {
                "M4 8h3l2-3h6l2 3h3v11H4zM12 17a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z"
            }
        }
    }
}

/// How big an `Icon` is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconSize {
    /// 20 px, next to text.
    Small,
    /// 28 px, the default.
    #[default]
    Medium,
    /// 48 px, for tiles.
    Large,
}

impl IconSize {
    fn class(self) -> &'static str {
        match self {
            IconSize::Small => "pu-icon pu-icon-small",
            IconSize::Medium => "pu-icon pu-icon-medium",
            IconSize::Large => "pu-icon pu-icon-large",
        }
    }
}

/// An inline icon in the colour of the surrounding text. Without a `label` it is decorative and
/// hidden from assistive technology; with one, the label is read.
#[component]
pub fn Icon(
    name: IconName,
    #[prop(optional)] size: IconSize,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let decorative = label.is_none();
    view! {
        <svg
            class=size.class()
            viewBox="0 0 24 24"
            aria-hidden=if decorative { "true" } else { "false" }
            role=if decorative { None } else { Some("img") }
            aria-label=label
            focusable="false"
        >
            <path d=name.path() />
        </svg>
    }
}

/// A two-column grid of `Tile`s. It adapts to the width.
#[component]
pub fn TileGrid(children: Children) -> impl IntoView {
    view! { <ul class="pu-tile-grid">{children()}</ul> }
}

/// A large tappable tile: an icon above a label. A `wide` tile spans the whole grid row and is
/// drawn in the primary colour.
#[component]
pub fn Tile(
    icon: IconName,
    #[prop(into)] label: String,
    on_press: Callback<()>,
    #[prop(optional)] wide: bool,
) -> impl IntoView {
    let item_class = if wide {
        "pu-tile-item pu-tile-item-wide"
    } else {
        "pu-tile-item"
    };
    let class = if wide {
        "pu-tile pu-tile-wide"
    } else {
        "pu-tile"
    };
    view! {
        <li class=item_class>
            <button type="button" class=class on:click=move |_| on_press.run(())>
                <Icon name=icon size=IconSize::Large />
                <span>{label}</span>
            </button>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::{CSS, IconName};

    const ALL: [IconName; 9] = [
        IconName::Dumbbell,
        IconName::Scan,
        IconName::List,
        IconName::Archive,
        IconName::Plus,
        IconName::Check,
        IconName::Back,
        IconName::Camera,
        IconName::Gear,
    ];

    #[test]
    fn every_icon_has_a_path() {
        for name in ALL {
            assert!(name.path().starts_with('M'), "{name:?}");
        }
    }

    #[test]
    fn tiles_are_at_least_6rem_high() {
        assert!(CSS.contains("min-height: 6rem"));
    }
}
