//! Screens `legal`: the privacy notice and the imprint. Owned by task #94.
//!
//! The texts belong to the owner of the app. This file holds the app's facts and clearly marked
//! placeholders in square brackets. They are Rust string consts, so the pages work offline. The
//! line "Replace this text before you share the app." shows while a placeholder is left.

use leptos::prelude::*;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Heading, Text, TextVariant};

use crate::nav::use_next;

/// Shown while a text still holds a placeholder.
pub const REPLACE_NOTICE: &str = "Replace this text before you share the app.";

/// One block of a notice: a heading and its paragraphs.
pub struct Block {
    pub heading: &'static str,
    pub paragraphs: &'static [&'static str],
}

pub const PRIVACY_TITLE: &str = "Privacy notice";
pub const PRIVACY: &[Block] = &[
    Block {
        heading: "Who is responsible",
        paragraphs: &["[Your name], [Your address], [Your e-mail]"],
    },
    Block {
        heading: "Your workout data",
        paragraphs: &[
            "All workout data lives on this phone, in the browser's storage (IndexedDB). It is not sent anywhere.",
            "The app has no accounts, no tracking, no analytics and sets no cookies.",
        ],
    },
    Block {
        heading: "Loading the page",
        paragraphs: &[
            "The app is hosted on GitHub Pages. When the page loads, GitHub sees the IP address of your phone.",
        ],
    },
    Block {
        heading: "Address search",
        paragraphs: &[
            "The optional address search for a gym sends the address you typed to OpenStreetMap (Nominatim). It is sent only when you tap \"Find position\".",
        ],
    },
    Block {
        heading: "Location, camera and photos",
        paragraphs: &[
            "The phone's location, camera and photos are used on this phone only, and only after you agree in the system dialog.",
        ],
    },
    Block {
        heading: "Sharing and backup files",
        paragraphs: &["A shared or backup file goes where you send it."],
    },
    Block {
        heading: "Your rights and contact",
        paragraphs: &["[Text about your rights and how to reach you]"],
    },
];

pub const IMPRINT_TITLE: &str = "Imprint";
pub const IMPRINT: &[Block] = &[
    Block {
        heading: "Provider",
        paragraphs: &["[Your name]", "[Your address]"],
    },
    Block {
        heading: "Contact",
        paragraphs: &["[Your e-mail]"],
    },
];

/// True while a text still holds a placeholder.
pub fn has_placeholder(blocks: &[Block]) -> bool {
    blocks
        .iter()
        .any(|b| b.paragraphs.iter().any(|p| p.contains('[')))
}

fn notice(title: &'static str, blocks: &'static [Block]) -> impl IntoView {
    use_next(Signal::stored(None));
    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>{title}</Heading>
                {has_placeholder(blocks)
                    .then(|| view! { <Text variant=TextVariant::Caption>{REPLACE_NOTICE}</Text> })}
                {blocks
                    .iter()
                    .map(|block| {
                        view! {
                            <Heading level=2>{block.heading}</Heading>
                            {block
                                .paragraphs
                                .iter()
                                .map(|p| view! { <Text>{*p}</Text> })
                                .collect_view()}
                        }
                    })
                    .collect_view()}
            </Stack>
        </Page>
    }
}

/// The privacy notice.
#[allow(non_snake_case)]
pub fn Privacy() -> impl IntoView {
    notice(PRIVACY_TITLE, PRIVACY)
}

/// The imprint.
#[allow(non_snake_case)]
pub fn Imprint() -> impl IntoView {
    notice(IMPRINT_TITLE, IMPRINT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_trigger_the_notice() {
        assert!(has_placeholder(PRIVACY));
        assert!(has_placeholder(IMPRINT));
        assert!(!has_placeholder(&[Block {
            heading: "h",
            paragraphs: &["done"],
        }]));
    }

    #[test]
    fn privacy_names_the_data_that_leaves_the_phone() {
        let all: String = PRIVACY
            .iter()
            .flat_map(|b| b.paragraphs.iter().copied())
            .collect();
        for word in ["GitHub Pages", "OpenStreetMap", "IndexedDB", "cookies"] {
            assert!(all.contains(word), "{word}");
        }
    }
}
