//! A badge: a small rounded square with one or two letters or an icon, in one of six tints.
//! Generic, no domain words (ADR 0010).

use crate::icon::{Icon, IconName, IconSize};
use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-badge {
  box-sizing: border-box;
  display: flex;
  flex: none;
  align-items: center;
  justify-content: center;
  width: 2.75rem;
  height: 2.75rem;
  overflow: hidden;
  border-radius: var(--pu-radius-m);
  font-size: var(--pu-text-caption);
  font-weight: 700;
  line-height: 1;
  white-space: nowrap;
}
.pu-badge-1 { background: var(--pu-tag-1); color: var(--pu-tag-1-fg); }
.pu-badge-2 { background: var(--pu-tag-2); color: var(--pu-tag-2-fg); }
.pu-badge-3 { background: var(--pu-tag-3); color: var(--pu-tag-3-fg); }
.pu-badge-4 { background: var(--pu-tag-4); color: var(--pu-tag-4-fg); }
.pu-badge-5 { background: var(--pu-tag-5); color: var(--pu-tag-5-fg); }
.pu-badge-6 { background: var(--pu-tag-6); color: var(--pu-tag-6-fg); }
"##;

/// Number of tints.
const TINTS: usize = 6;

/// The classes for a tint; any number picks one of the six.
fn badge_class(tint: usize) -> String {
    format!("pu-badge pu-badge-{}", tint % TINTS + 1)
}

/// A rounded square that shows `icon`, or else the first two characters of `text`. `tint` picks
/// one of six colors (counted from 0, and it wraps around). Without a `label` it is decorative.
#[component]
pub fn Badge(
    #[prop(into, optional)] text: String,
    #[prop(optional)] icon: Option<IconName>,
    #[prop(optional)] tint: usize,
    #[prop(into, optional)] label: Option<String>,
) -> impl IntoView {
    let content = match icon {
        Some(name) => view! { <Icon name=name size=IconSize::Medium /> }.into_any(),
        None => {
            let letters: String = text.chars().take(2).collect();
            view! { <span aria-hidden="true">{letters}</span> }.into_any()
        }
    };
    let decorative = label.is_none();
    view! {
        <span
            class=badge_class(tint)
            role=if decorative { None } else { Some("img") }
            aria-hidden=decorative.then_some("true")
            aria-label=label
        >
            {content}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tints_wrap_around_six() {
        assert_eq!(badge_class(0), "pu-badge pu-badge-1");
        assert_eq!(badge_class(5), "pu-badge pu-badge-6");
        assert_eq!(badge_class(6), "pu-badge pu-badge-1");
        for i in 1..=TINTS {
            assert!(CSS.contains(&format!(".pu-badge-{i} {{")));
        }
    }
}
