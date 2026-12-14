//! Avatar: a round image, or initials on a color. Generic, no domain words (ADR 0010).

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
