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
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
  flex: 1 1 auto;
  gap: var(--pu-space-3);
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
  gap: var(--pu-space-2);
  min-height: 6rem;
  padding: var(--pu-space-3);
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
  text-align: center;
  overflow-wrap: normal;
  word-break: normal;
  text-wrap: balance;
}
.pu-tile-wide .pu-icon {
  color: var(--pu-primary-fg);
}
.pu-tile-detail {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 400;
  color: var(--pu-muted);
}
.pu-tile-wide .pu-tile-detail {
  color: var(--pu-primary-fg);
  opacity: 0.85;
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
    /// An arrow head pointing right.
    ChevronRight,
    /// A pencil.
    Pencil,
    /// Two sliders.
    Sliders,
    /// A price tag.
    Tag,
    /// Two overlapping sheets.
    Copy,
    /// A bin with a lid.
    Trash,
    /// A stopwatch.
    Timer,
    /// A paint palette.
    Palette,
    /// A circle with an i.
    Info,
    /// A stack of discs.
    Plates,
    /// A map pin.
    Pin,
    /// A house.
    Home,
    /// Bars on two axes.
    Chart,
    /// Three dots in a row.
    More,
    /// A head and shoulders.
    Person,
    /// A five-pointed star.
    Star,
    /// An arrow that turns back.
    Undo,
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
            IconName::ChevronRight => "M9 5l7 7-7 7",
            IconName::Pencil => "M4 20l1-4L16.5 4.5a2.1 2.1 0 0 1 3 3L8 19zM14 7l3 3",
            IconName::Sliders => "M4 7h9M17 7h3M4 17h3M11 17h9M15 5v4M9 15v4",
            IconName::Tag => "M3 12V4h8l10 10-8 8zM7.5 8h.01",
            IconName::Copy => "M9 9h11v11H9zM5 15H4V4h11v1",
            IconName::Trash => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6",
            IconName::Timer => "M12 21a8 8 0 1 0 0-16 8 8 0 0 0 0 16zM12 9v4l2.5 2M9.5 2.5h5",
            IconName::Palette => {
                "M12 3a9 9 0 1 0 0 18c1.5 0 2-1 1.5-2-.6-1.2.2-2.5 1.5-2.5H17a4 4 0 0 0 4-4c0-5-4-9.5-9-9.5zM7.5 11h.01M10 7.5h.01M14.5 7.5h.01"
            }
            IconName::Info => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 11v6M12 7.5h.01",
            IconName::Pin => {
                "M12 21s-6-5.3-6-10.5a6 6 0 0 1 12 0C18 15.7 12 21 12 21zM12 12.5a2 2 0 1 0 0-4 2 2 0 0 0 0 4z"
            }
            IconName::Home => "M3 11l9-7 9 7M5.5 10v10h13V10M10 20v-6h4v6",
            IconName::Chart => "M4 4v16h16M8 16v-4M12.5 16V8M17 16v-6",
            IconName::More => {
                "M5 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2zM12 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2zM19 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2z"
            }
            IconName::Person => "M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4.5 20a7.5 7.5 0 0 1 15 0",
            IconName::Star => {
                "M12 3.5l2.6 5.3 5.9.9-4.2 4.1 1 5.8-5.3-2.8-5.3 2.8 1-5.8-4.2-4.1 5.9-.9z"
            }
            IconName::Undo => "M9 5l-5 5 5 5M4 10h10a5 5 0 0 1 0 10h-3",
            IconName::Plates => {
                "M4 7c0-1.1 3.6-2 8-2s8 .9 8 2-3.6 2-8 2-8-.9-8-2zM4 7v5c0 1.1 3.6 2 8 2s8-.9 8-2V7M4 12v5c0 1.1 3.6 2 8 2s8-.9 8-2v-5"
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
/// drawn in the primary colour. An optional `detail` is a small muted line under the label.
#[component]
pub fn Tile(
    icon: IconName,
    #[prop(into)] label: String,
    on_press: Callback<()>,
    #[prop(optional)] wide: bool,
    #[prop(optional, into)] detail: Option<Signal<String>>,
) -> impl IntoView {
    let detail_view = detail.map(|detail| {
        view! { <span class="pu-tile-detail">{move || detail.get()}</span> }
    });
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
                {detail_view}
            </button>
        </li>
    }
}

#[cfg(test)]
mod tests {
    use super::{CSS, IconName};

    const ALL: [IconName; 26] = [
        IconName::Dumbbell,
        IconName::Scan,
        IconName::List,
        IconName::Archive,
        IconName::Plus,
        IconName::Check,
        IconName::Back,
        IconName::Camera,
        IconName::Gear,
        IconName::ChevronRight,
        IconName::Pencil,
        IconName::Sliders,
        IconName::Tag,
        IconName::Copy,
        IconName::Trash,
        IconName::Timer,
        IconName::Palette,
        IconName::Info,
        IconName::Plates,
        IconName::Pin,
        IconName::Home,
        IconName::Chart,
        IconName::More,
        IconName::Person,
        IconName::Star,
        IconName::Undo,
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

    #[test]
    fn wide_tile_label_wraps_by_whole_words_and_stays_centred() {
        let rule = CSS
            .split(".pu-tile-wide {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(rule.contains("text-align: center"));
        assert!(rule.contains("overflow-wrap: normal"));
        assert!(rule.contains("word-break: normal"));
    }
}
