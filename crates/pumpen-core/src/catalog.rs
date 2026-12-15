//! Built-in machine catalog: makers, models and QR patterns (ADR 0007). Owned by task #26.
//!
//! The catalog uses plain data types (grams, integer ranges, chars). Turning a match into a
//! machine is the machines task. Honest data only: an entry is added only with an official
//! maker page quoted as a source comment next to it. The built-in tables below are empty for
//! both makers, because no official model page or QR format could be verified.

use crate::kinds::{ExerciseKind, MachineType};
use std::sync::OnceLock;

/// A default weight list: `count` weights from `start_g`, each `step_g` apart (grams).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogWeights {
    pub start_g: u32,
    pub step_g: u32,
    pub count: u32,
}

/// The value range of a machine setting field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogKind {
    Number { min: i32, max: i32 },
    Letter { min: char, max: char },
    OnOff,
    Choice(&'static [&'static str]),
}

/// A setting field of a model (for example a seat height).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogField {
    pub name: &'static str,
    pub kind: CatalogKind,
}

/// A model that can pre-fill a new machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogModel {
    pub maker: &'static str,
    pub name: &'static str,
    pub machine_type: MachineType,
    pub exercise_kind: ExerciseKind,
    pub exercise_name: &'static str,
    pub weights: Option<CatalogWeights>,
    pub setting_fields: &'static [CatalogField],
    pub per_exercise_only: bool,
}

/// How a QR text is compared with a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrRule {
    Exact(&'static str),
    Prefix(&'static str),
}

/// A QR pattern that points at one model of one maker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QrPattern {
    pub maker: &'static str,
    pub model: &'static str,
    pub rule: QrRule,
}

/// A set of makers, models and QR patterns.
#[derive(Debug, Clone)]
pub struct Catalog {
    makers: Vec<&'static str>,
    models: Vec<CatalogModel>,
    patterns: Vec<QrPattern>,
}

// Makers named by ADR 0007. Models: none yet, no official source verified.
const BUILTIN_MAKERS: &[&str] = &["Technogym", "gym80"];
// Source for each entry goes in a comment next to it (official maker page URL).
const BUILTIN_MODELS: &[CatalogModel] = &[];
// QR patterns are added once a maker's format is known from an official page.
const BUILTIN_PATTERNS: &[QrPattern] = &[];

impl Catalog {
    /// The built-in catalog.
    pub fn builtin() -> &'static Catalog {
        static BUILTIN: OnceLock<Catalog> = OnceLock::new();
        BUILTIN.get_or_init(|| {
            Catalog::from_tables(
                BUILTIN_MAKERS.to_vec(),
                BUILTIN_MODELS.to_vec(),
                BUILTIN_PATTERNS.to_vec(),
            )
        })
    }

    /// Builds a catalog from tables (used by tests).
    pub fn from_tables(
        makers: Vec<&'static str>,
        models: Vec<CatalogModel>,
        patterns: Vec<QrPattern>,
    ) -> Catalog {
        Catalog {
            makers,
            models,
            patterns,
        }
    }

    pub fn makers(&self) -> Vec<&str> {
        self.makers.clone()
    }

    pub fn models_of(&self, maker: &str) -> Vec<&CatalogModel> {
        self.models.iter().filter(|m| m.maker == maker).collect()
    }

    /// Models of `maker` whose name contains `query`, ignoring case.
    pub fn search_models(&self, maker: &str, query: &str) -> Vec<&CatalogModel> {
        let query = query.to_lowercase();
        self.models_of(maker)
            .into_iter()
            .filter(|m| m.name.to_lowercase().contains(&query))
            .collect()
    }

    /// Matches a QR text: trimmed, case-sensitive, exact beats prefix, longest prefix wins.
    pub fn find_by_code(&self, text: &str) -> Option<&CatalogModel> {
        let text = text.trim();
        let exact = self
            .patterns
            .iter()
            .find(|p| matches!(p.rule, QrRule::Exact(code) if code == text));
        let hit = exact.or_else(|| {
            self.patterns
                .iter()
                .filter_map(|p| match p.rule {
                    QrRule::Prefix(prefix) if text.starts_with(prefix) => Some((prefix.len(), p)),
                    _ => None,
                })
                .max_by_key(|(len, _)| *len)
                .map(|(_, p)| p)
        })?;
        self.models
            .iter()
            .find(|m| m.maker == hit.maker && m.name == hit.model)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(maker: &'static str, name: &'static str) -> CatalogModel {
        CatalogModel {
            maker,
            name,
            machine_type: MachineType::Selectorized,
            exercise_kind: ExerciseKind::Machine,
            exercise_name: "Test",
            weights: Some(CatalogWeights {
                start_g: 5_000,
                step_g: 5_000,
                count: 10,
            }),
            setting_fields: &[],
            per_exercise_only: false,
        }
    }

    fn pat(model: &'static str, rule: QrRule) -> QrPattern {
        QrPattern {
            maker: "Test",
            model,
            rule,
        }
    }

    fn test_catalog() -> Catalog {
        Catalog::from_tables(
            vec!["Technogym", "Test"],
            vec![
                model("Test", "Exact"),
                model("Test", "Short"),
                model("Test", "Long"),
                model("Technogym", "Chest Press"),
                model("Technogym", "Leg PRESS"),
                model("Technogym", "Row"),
            ],
            vec![
                pat("Short", QrRule::Prefix("AB")),
                pat("Long", QrRule::Prefix("ABC")),
                pat("Exact", QrRule::Exact("ABC-123")),
            ],
        )
    }

    #[test]
    fn exact_beats_prefix_longer_beats_shorter_none_is_none() {
        let c = test_catalog();
        assert_eq!(c.find_by_code("ABC-123").unwrap().name, "Exact");
        assert_eq!(c.find_by_code("ABC-999").unwrap().name, "Long");
        assert_eq!(c.find_by_code("ABX").unwrap().name, "Short");
        assert!(c.find_by_code("XYZ").is_none());
        assert!(Catalog::builtin().find_by_code("anything").is_none());
    }

    #[test]
    fn trimmed_and_case_sensitive() {
        let c = Catalog::from_tables(
            vec!["Test"],
            vec![model("Test", "Exact")],
            vec![pat("Exact", QrRule::Exact("ABC-123"))],
        );
        assert!(c.find_by_code("  ABC-123  ").is_some());
        assert!(c.find_by_code("abc-123").is_none());
    }

    #[test]
    fn search_ignores_case_and_maker() {
        let c = test_catalog();
        let names: Vec<_> = c
            .search_models("Technogym", "press")
            .iter()
            .map(|m| m.name)
            .collect();
        assert_eq!(names, ["Chest Press", "Leg PRESS"]);
        assert!(c.search_models("Technogym", "zzz").is_empty());
        assert!(c.search_models("Test", "press").is_empty());
        assert_eq!(c.models_of("Technogym").len(), 3);
    }

    #[test]
    fn builtin_is_consistent() {
        let c = Catalog::builtin();
        let makers = c.makers();
        assert!(makers.contains(&"Technogym"));
        assert!(makers.contains(&"gym80"));
        for maker in &makers {
            let models = c.models_of(maker);
            let mut names: Vec<_> = models.iter().map(|m| m.name).collect();
            names.sort_unstable();
            let total = names.len();
            names.dedup();
            assert_eq!(names.len(), total, "duplicate model names for {maker}");
            for m in models {
                if let Some(w) = m.weights {
                    assert!(w.count > 0 && w.step_g > 0, "{}", m.name);
                }
                for f in m.setting_fields {
                    match f.kind {
                        CatalogKind::Number { min, max } => assert!(min <= max, "{}", f.name),
                        CatalogKind::Letter { min, max } => {
                            assert!(min.is_ascii_uppercase(), "{}", f.name);
                            assert!(max.is_ascii_uppercase(), "{}", f.name);
                            assert!(min <= max, "{}", f.name);
                        }
                        CatalogKind::OnOff => {}
                        CatalogKind::Choice(o) => {
                            assert!(
                                crate::settings::SettingKind::new_choice(
                                    o.iter().map(|s| s.to_string()).collect()
                                )
                                .is_ok(),
                                "{}",
                                f.name
                            );
                        }
                    }
                }
            }
        }
        for p in BUILTIN_PATTERNS {
            assert!(makers.contains(&p.maker));
            assert!(
                c.models_of(p.maker).iter().any(|m| m.name == p.model),
                "pattern points at unknown model {}",
                p.model
            );
        }
    }
}
