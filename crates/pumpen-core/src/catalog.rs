//! Built-in machine catalog: makers, models and QR patterns (ADR 0007). Owned by task #26.
//!
//! The catalog uses plain data types (grams, integer ranges, chars). Turning a match into a
//! machine is the machines task. Honest data only: an entry is added only with an official
//! maker page quoted as a source comment next to it. There are no built-in QR patterns, because
//! no maker publishes the format of its codes.

use crate::exercise_catalog::{fold, match_name};
use crate::kinds::MachineType;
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
    /// The product line, by which a list of models is grouped.
    pub line: &'static str,
    pub name: &'static str,
    pub machine_type: MachineType,
    /// Names of entries of [`crate::exercise_catalog::STARTERS`], the main one first.
    pub exercises: &'static [&'static str],
    pub weights: Option<CatalogWeights>,
    pub setting_fields: &'static [CatalogField],
    pub per_exercise_only: bool,
}

/// The models of one line of a maker.
struct Line {
    maker: &'static str,
    line: &'static str,
    machine_type: MachineType,
    /// Name and exercises.
    models: &'static [(&'static str, &'static [&'static str])],
}

impl Line {
    fn models(&self) -> impl Iterator<Item = CatalogModel> + use<'_> {
        self.models.iter().map(|&(name, exercises)| CatalogModel {
            maker: self.maker,
            line: self.line,
            name,
            machine_type: self.machine_type,
            exercises,
            // No maker page states weight steps or seat positions.
            weights: None,
            setting_fields: &[],
            per_exercise_only: false,
        })
    }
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

const BUILTIN_MAKERS: &[&str] = &[
    "Technogym",
    "gym80",
    "Life Fitness",
    "Hammer Strength",
    "Matrix",
];

// Every name was found on the page named above its group on 2026-12-23; the exercises are our
// own assignment from the name.
const BUILTIN_LINES: &[Line] = &[
    // Source (2026-12-23): https://www.technogym.com/en-US/category/selection-700/
    Line {
        maker: "Technogym",
        line: "Selection 700",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Selection 700 Low Row", &["Seated row"]),
            ("Selection 700 Leg Press", &["Leg press"]),
            ("Selection 700 Vertical Traction", &["Lat pulldown"]),
            (
                "Selection 700 Dual Leg Curl / Extension",
                &["Leg extension", "Leg curl"],
            ),
            ("Selection 700 Lat Machine", &["Lat pulldown"]),
            (
                "Selection 700 Dual Abductor / Adductor",
                &["Hip abduction", "Hip adduction"],
            ),
            ("Selection 700 Abdominal Crunch", &["Ab crunch machine"]),
            ("Selection 700 Lower Back", &["Back extension"]),
            ("Selection 700 Chest Press", &["Chest press"]),
            ("Selection 700 Leg Curl", &["Leg curl"]),
            ("Selection 700 Shoulder Press", &["Shoulder press"]),
            (
                "Selection 700 Multi Hip",
                &["Glute kickback", "Hip abduction", "Hip adduction"],
            ),
            ("Selection 700 Leg Extension", &["Leg extension"]),
            (
                "Selection 700 Dual Biceps/Triceps",
                &["Biceps curl machine", "Triceps extension machine"],
            ),
            (
                "Selection 700 Dual Pectoral / Reverse Fly",
                &["Pec fly", "Rear delt fly"],
            ),
            ("Selection 700 Delts Machine", &["Lateral raise machine"]),
        ],
    },
    // Source (2026-12-23): https://www.technogym.com/en-US/category/selection-900/
    Line {
        maker: "Technogym",
        line: "Selection 900",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Selection 900 Standing Calf", &["Standing calf raise"]),
            ("Selection 900 Glute Press", &["Glute kickback"]),
            ("Selection 900 Hip Thrust", &["Hip thrust machine"]),
            (
                "Selection 900 Arm Extension",
                &["Triceps extension machine"],
            ),
            ("Selection 900 Adductor", &["Hip adduction"]),
            ("Selection 900 Low Row", &["Seated row"]),
            ("Selection 900 Lower Back", &["Back extension"]),
            ("Selection 900 Shoulder Press", &["Shoulder press"]),
            ("Selection 900 Leg Extension", &["Leg extension"]),
            ("Selection 900 Lat Machine", &["Lat pulldown"]),
            ("Selection 900 Pectoral", &["Pec fly"]),
            ("Selection 900 Total Abdominal", &["Ab crunch machine"]),
            ("Selection 900 Rotary Torso", &["Torso rotation"]),
            ("Selection 900 Vertical Traction", &["Lat pulldown"]),
            ("Selection 900 Leg Press", &["Leg press"]),
            ("Selection 900 Prone Leg Curl", &["Lying leg curl"]),
            ("Selection 900 Delts Machine", &["Lateral raise machine"]),
            ("Selection 900 Chest Press", &["Chest press"]),
            ("Selection 900 Arm Curl", &["Biceps curl machine"]),
            ("Selection 900 Abdominal Crunch", &["Ab crunch machine"]),
            ("Selection 900 Leg Curl", &["Leg curl"]),
            ("Selection 900 Reverse Fly", &["Rear delt fly"]),
        ],
    },
    // Source (2026-12-23): https://www.technogym.com/en-US/category/artis/
    // Source (2026-12-23): https://www.technogym.com/en-US/category/selectorized-strength-machines/
    Line {
        maker: "Technogym",
        line: "Artis",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Artis Lat Machine", &["Lat pulldown"]),
            ("Artis Pectoral", &["Pec fly"]),
            ("Artis Squat", &["Squat"]),
            ("Artis Adductor", &["Hip adduction"]),
            ("Artis Abductor", &["Hip abduction"]),
            ("Artis Leg Press", &["Leg press"]),
            ("Artis Shoulder Press", &["Shoulder press"]),
            ("Artis Chest Press", &["Chest press"]),
            ("Artis Vertical Traction", &["Lat pulldown"]),
            ("Artis Low Row", &["Seated row"]),
            ("Artis Leg Curl", &["Leg curl"]),
            ("Artis Leg Extension", &["Leg extension"]),
            ("Artis Arm Curl", &["Biceps curl machine"]),
            ("Artis Arm Extension", &["Triceps extension machine"]),
            ("Artis Rotary Torso", &["Torso rotation"]),
            ("Artis Lower Back", &["Back extension"]),
            ("Artis Total Abdominal", &["Ab crunch machine"]),
        ],
    },
    // Source (2026-12-23): https://www.technogym.com/en-US/category/pure-strength/
    Line {
        maker: "Technogym",
        line: "Pure Strength",
        machine_type: MachineType::PlateLoaded,
        models: &[
            ("Pure Strength Hip Thrust", &["Hip thrust machine"]),
            ("Pure Strength Linear Leg Press", &["Leg press"]),
            ("Pure Strength Leg Press", &["Leg press"]),
            ("Pure Strength Hack Squat", &["Hack squat"]),
            ("Pure Strength Belt Squat", &["Squat"]),
            ("Pure Strength Row", &["Seated row"]),
            (
                "Pure Strength Incline Chest Press",
                &["Incline chest press"],
            ),
            ("Pure Strength Chest Press", &["Chest press"]),
            ("Pure Strength Shoulder Press", &["Shoulder press"]),
            ("Pure Strength Seated Calf", &["Seated calf raise"]),
            ("Pure Strength Low Row", &["Seated row"]),
            ("Pure Strength Biceps", &["Biceps curl machine"]),
            ("Pure Strength Rear Kick", &["Glute kickback"]),
            ("Pure Strength Pullover", &["Pullover"]),
            ("Pure Strength Seated Dip", &["Dips"]),
            ("Pure Strength Calf", &["Standing calf raise"]),
            ("Pure Strength Leg Extension", &["Leg extension"]),
            ("Pure Strength Standing Leg Curl", &["Leg curl"]),
            ("Pure Strength Standing Abductor", &["Hip abduction"]),
            ("Pure Strength Pulldown", &["Lat pulldown"]),
            ("Pure Strength Wide Chest Press", &["Chest press"]),
            ("Pure Strength Deadlift", &["Deadlift"]),
        ],
    },
    // Source (2026-12-23): https://www.technogym.com/en-US/category/excite/
    // Source (2026-12-23): https://www.technogym.com/en-US/category/artis/
    // Source (2026-12-23, Skillrow): https://www.technogym.com/en-CA/product/skillrow_DJR0NDT.html
    Line {
        maker: "Technogym",
        line: "Other",
        machine_type: MachineType::Other,
        models: &[
            ("Excite+ Run", &["Treadmill"]),
            ("Excite+ Bike", &["Exercise bike"]),
            ("Excite+ Synchro", &["Cross trainer"]),
            ("Excite+ Climb", &["Stair climber"]),
            ("Skillrow", &["Rowing machine"]),
            ("Artis Run", &["Treadmill"]),
            ("Artis Bike", &["Exercise bike"]),
            ("Artis Synchro", &["Cross trainer"]),
            ("Artis Climb", &["Stair climber"]),
        ],
    },
    // Source (2026-12-23): https://gym80.de/produktserien/weight-stack/ (and /page/2/, /page/3/)
    // Source (2026-12-23): https://gym80.de/en/all-products/ (and /page/2/)
    Line {
        maker: "gym80",
        line: "Selectorized",
        machine_type: MachineType::Selectorized,
        models: &[
            ("3016 Seated chest press", &["Chest press"]),
            ("3020 Lat pulldown machine", &["Lat pulldown"]),
            ("3040 Seated row machine", &["Seated row"]),
            ("3039 Seated row without chest support", &["Seated row"]),
            ("3030 Seated leg press", &["Leg press"]),
            ("3031 Lying leg press", &["Leg press"]),
            ("3001 Leg extension", &["Leg extension"]),
            ("3002 Lying leg curl", &["Lying leg curl"]),
            ("3003 Seated leg curl", &["Seated leg curl"]),
            ("3013 Standing leg curl", &["Leg curl"]),
            ("3032 Shoulder press", &["Shoulder press"]),
            ("3050 Seithebemaschine", &["Lateral raise machine"]),
            ("3028 Abduction machine", &["Hip abduction"]),
            ("3029 Adduction machine", &["Hip adduction"]),
            ("3022 Butterfly", &["Pec fly"]),
            ("3021 Butterfly with pads", &["Pec fly"]),
            ("3025 Butterfly reverse", &["Rear delt fly"]),
            ("3037 Abdominal machine", &["Ab crunch machine"]),
            ("3008 Abdominal crunch", &["Ab crunch machine"]),
            ("3124 Crunchmaschine", &["Ab crunch machine"]),
            ("3225 Rotationsmaschine", &["Torso rotation"]),
            ("3007 Lower back machine", &["Back extension"]),
            ("3038 Lower back machine", &["Back extension"]),
            ("3018 Standing calf raise machine", &["Standing calf raise"]),
            ("3027 Seated calf press", &["Seated calf raise"]),
            ("3004 Kneeling glutes kick", &["Glute kickback"]),
            ("3005 Gluteus kick radial", &["Glute kickback"]),
            ("3010 Biceps machine", &["Biceps curl machine"]),
            ("3011 Triceps extension", &["Triceps extension machine"]),
            ("3036 Dip machine", &["Dips"]),
            ("3012N Pull over machine", &["Pullover"]),
            ("3041 Dual chest press", &["Chest press"]),
            ("3042 Dual incline chest press", &["Incline chest press"]),
            ("3043 Dual shoulder press", &["Shoulder press"]),
            ("3044 Dual lat pulldown", &["Lat pulldown"]),
            ("3045 Dual seated row", &["Seated row"]),
            ("3046 Dual leg press", &["Leg press"]),
        ],
    },
    // Source (2026-12-23): https://gym80.de/produktserien/plate-loaded/ (and /page/2/)
    Line {
        maker: "gym80",
        line: "Plate loaded",
        machine_type: MachineType::PlateLoaded,
        models: &[
            ("4336N Pure Kraft Beinstrecker", &["Leg extension"]),
            ("4337N Pure Kraft Beinbeuger", &["Leg curl"]),
            ("4023 Pure Kraft 45 Grad Beinpresse", &["Leg press"]),
            ("4326 Pure Kraft Brustmaschine Dual", &["Chest press"]),
            ("4340 Pure Kraft High Row Dual", &["Seated row"]),
            (
                "4322 Pure Kraft Rudermaschine sitzend Dual",
                &["Seated row"],
            ),
            ("4320 Pure Kraft Schultermaschine Dual", &["Shoulder press"]),
            ("4038N Pure Kraft Kniebeugemaschine", &["Squat"]),
            ("4159N Pure Kraft Hackenschmidt", &["Hack squat"]),
            (
                "4026 Pure Kraft Wadenmaschine sitzend",
                &["Seated calf raise"],
            ),
            ("4341 Pure Kraft Butterfly Dual", &["Pec fly"]),
            (
                "4343 Pure Kraft Bauchmuskelmaschine Crunch",
                &["Ab crunch machine"],
            ),
        ],
    },
    // Source (2026-12-23): https://gym80.de/produktserien/weight-stack/page/3/
    Line {
        maker: "gym80",
        line: "Cable tower",
        machine_type: MachineType::CableTower,
        models: &[("4012 Kabelzug Crossover verstellbar", &["Cable crossover"])],
    },
    // Source (2026-12-23): https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/insignia-series
    Line {
        maker: "Life Fitness",
        line: "Insignia Series",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Insignia Series Chest Press", &["Chest press"]),
            ("Insignia Series Pulldown", &["Lat pulldown"]),
            ("Insignia Series Row", &["Seated row"]),
            ("Insignia Series Shoulder Press", &["Shoulder press"]),
            ("Insignia Series Arc Leg Press", &["Leg press"]),
            ("Insignia Series Leg Extension", &["Leg extension"]),
            ("Insignia Series Leg Curl", &["Leg curl"]),
            ("Insignia Series Seated Leg Curl", &["Seated leg curl"]),
            (
                "Insignia Series Hip Abduction / Adduction",
                &["Hip abduction", "Hip adduction"],
            ),
            (
                "Insignia Series Pectoral Fly/Rear Deltoid",
                &["Pec fly", "Rear delt fly"],
            ),
            ("Insignia Series Abdominal", &["Ab crunch machine"]),
            ("Insignia Series Back Extension", &["Back extension"]),
            ("Insignia Series Calf Extension", &["Seated calf raise"]),
            ("Insignia Series Glute", &["Glute kickback"]),
            ("Insignia Series Biceps Curl", &["Biceps curl machine"]),
            (
                "Insignia Series Triceps Press",
                &["Triceps extension machine"],
            ),
            (
                "Insignia Series Triceps Extension",
                &["Triceps extension machine"],
            ),
            ("Insignia Series Lateral Raise", &["Lateral raise machine"]),
            ("Insignia Series Torso Rotation", &["Torso rotation"]),
            (
                "Insignia Series Assist Dip Chin",
                &["Assisted pull-up", "Assisted dip"],
            ),
        ],
    },
    // Source (2026-12-23): https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/axiom-series
    Line {
        maker: "Life Fitness",
        line: "Axiom Series",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Axiom Series Chest Press", &["Chest press"]),
            ("Axiom Series Lat Pulldown", &["Lat pulldown"]),
            ("Axiom Series Seated Row", &["Seated row"]),
            ("Axiom Series Shoulder Press", &["Shoulder press"]),
            ("Axiom Series Leg Press", &["Leg press"]),
            ("Axiom Series Leg Extension", &["Leg extension"]),
            ("Axiom Series Leg Curl", &["Leg curl"]),
            (
                "Axiom Series Hip Abductor Adductor",
                &["Hip abduction", "Hip adduction"],
            ),
        ],
    },
    // Source (2026-12-23): https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/hammer-strength-select
    Line {
        maker: "Hammer Strength",
        line: "Select",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Select Chest Press", &["Chest press"]),
            ("Select Lat Pulldown", &["Lat pulldown"]),
            ("Select Seated Row", &["Seated row"]),
            ("Select Shoulder Press", &["Shoulder press"]),
            ("Select Seated Leg Press", &["Leg press"]),
            ("Select Leg Extension", &["Leg extension"]),
            ("Select Leg Curl", &["Leg curl"]),
            ("Select Seated Leg Curl", &["Seated leg curl"]),
            ("Select Hip Abduction", &["Hip abduction"]),
            ("Select Hip Adduction", &["Hip adduction"]),
            ("Select Pectoral Fly", &["Pec fly"]),
            ("Select Abdominal Crunch", &["Ab crunch machine"]),
            ("Select Back Extension", &["Back extension"]),
            ("Select Standing Calf", &["Standing calf raise"]),
            ("Select Hip and Glute", &["Glute kickback"]),
            ("Select Biceps Curl", &["Biceps curl machine"]),
            ("Select Triceps Extension", &["Triceps extension machine"]),
            (
                "Select Assist Dip Chin",
                &["Assisted pull-up", "Assisted dip"],
            ),
        ],
    },
    // Source (2026-12-23): https://www.lifefitness.com/en-us/catalog/strength-training/plate-loaded/hammer-strength
    Line {
        maker: "Hammer Strength",
        line: "Plate loaded",
        machine_type: MachineType::PlateLoaded,
        models: &[
            ("Iso-Lateral Bench Press", &["Chest press"]),
            ("Iso-Lateral Incline Press", &["Incline chest press"]),
            ("Iso-Lateral Front Lat Pulldown", &["Lat pulldown"]),
            ("Iso-Lateral Row", &["Seated row"]),
            ("Iso-Lateral Shoulder Press", &["Shoulder press"]),
            ("Plate Loaded Linear Leg Press", &["Leg press"]),
            ("Plate Loaded Hack Squat", &["Hack squat"]),
            ("Plate Loaded Glute Drive", &["Hip thrust machine"]),
        ],
    },
    // Source (2026-12-23): https://world.matrixfitness.com/eng/strength/catalog?series=ultra
    Line {
        maker: "Matrix",
        line: "Ultra",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Ultra Converging Chest Press", &["Chest press"]),
            ("Ultra Diverging Lat Pulldown", &["Lat pulldown"]),
            ("Ultra Diverging Seated Row", &["Seated row"]),
            ("Ultra Converging Shoulder Press", &["Shoulder press"]),
            ("Ultra Leg Press", &["Leg press"]),
            ("Ultra Leg Extension", &["Leg extension"]),
            ("Ultra Seated Leg Curl", &["Seated leg curl"]),
            ("Ultra Hip Abductor", &["Hip abduction"]),
            ("Ultra Hip Adductor", &["Hip adduction"]),
            ("Ultra Pec Fly / Rear Delt", &["Pec fly", "Rear delt fly"]),
            ("Ultra Abdominal Crunch", &["Ab crunch machine"]),
            ("Ultra Back Extension", &["Back extension"]),
            ("Ultra Calf Extension", &["Seated calf raise"]),
            ("Ultra Glute", &["Glute kickback"]),
        ],
    },
    // Source (2026-12-23): https://world.matrixfitness.com/eng/strength/catalog?series=aura
    Line {
        maker: "Matrix",
        line: "Aura",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Aura Chest Press", &["Chest press"]),
            ("Aura Lat Pulldown", &["Lat pulldown"]),
            ("Aura Seated Row", &["Seated row"]),
            ("Aura Leg Press", &["Leg press"]),
        ],
    },
    // Source (2026-12-23): https://world.matrixfitness.com/eng/strength/catalog?series=versa
    Line {
        maker: "Matrix",
        line: "Versa",
        machine_type: MachineType::Selectorized,
        models: &[
            ("Versa Converging Chest Press", &["Chest press"]),
            (
                "Versa Leg Press / Calf Press",
                &["Leg press", "Leg press calf raise"],
            ),
            (
                "Versa Hip Abductor / Adductor",
                &["Hip abduction", "Hip adduction"],
            ),
        ],
    },
    // Source (2026-12-23): https://my.matrixfitness.com/eng/strength/catalog?modalities=plate-loaded
    Line {
        maker: "Matrix",
        line: "Magnum",
        machine_type: MachineType::PlateLoaded,
        models: &[
            ("Magnum Supine Bench Press", &["Chest press"]),
            ("Magnum Lat Pulldown", &["Lat pulldown"]),
            ("Magnum 45-degree Leg Press", &["Leg press"]),
            ("Magnum Hack Squat", &["Hack squat"]),
        ],
    },
];
// QR patterns are added once a maker's format is known from an official page.
const BUILTIN_PATTERNS: &[QrPattern] = &[];

impl Catalog {
    /// The built-in catalog.
    pub fn builtin() -> &'static Catalog {
        static BUILTIN: OnceLock<Catalog> = OnceLock::new();
        BUILTIN.get_or_init(|| {
            Catalog::from_tables(
                BUILTIN_MAKERS.to_vec(),
                BUILTIN_LINES.iter().flat_map(Line::models).collect(),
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

    /// The models of `maker`, ignoring case, in the order of the table.
    pub fn models_of(&self, maker: &str) -> Vec<&CatalogModel> {
        let maker = maker.trim();
        self.models
            .iter()
            .filter(|m| m.maker.eq_ignore_ascii_case(maker))
            .collect()
    }

    /// Models of `maker` that have every word of `query`, in any order, in their name, their
    /// exercises or the search words of those (see [`fold`]).
    pub fn search_models(&self, maker: &str, query: &str) -> Vec<&CatalogModel> {
        let query = fold(query);
        self.models_of(maker)
            .into_iter()
            .filter(|m| {
                let mut words = vec![m.name];
                for name in m.exercises {
                    words.push(name);
                    words.extend(match_name(name).into_iter().flat_map(|s| s.also));
                }
                let text = fold(&words.join(" "));
                query.split_whitespace().all(|word| text.contains(word))
            })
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
            line: "Line",
            name,
            machine_type: MachineType::Selectorized,
            exercises: &["Plank"],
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
        assert!(c.search_models("Test", "leg").is_empty());
        assert_eq!(c.models_of("Technogym").len(), 3);
    }

    #[test]
    fn words_in_any_order_find_a_model_by_its_exercise_too() {
        let c = Catalog::builtin();
        for query in ["beinpresse 700", "700 Beinpresse", "leg press 700"] {
            let found = c.search_models("Technogym", query);
            assert!(
                found.iter().any(|m| m.name == "Selection 700 Leg Press"),
                "{query}"
            );
            assert!(found.iter().all(|m| m.name.contains("700")), "{query}");
        }
    }

    #[test]
    fn every_model_has_exercises_of_the_starter_list() {
        let c = Catalog::builtin();
        let count: Vec<usize> = c.makers().iter().map(|m| c.models_of(m).len()).collect();
        assert_eq!(count, [86, 50, 28, 26, 25]);
        assert!(c.models.iter().all(|m| c.makers().contains(&m.maker)));
        for m in &c.models {
            assert!(!m.exercises.is_empty(), "{}", m.name);
            for name in m.exercises {
                let starter = match_name(name).map(|s| s.name);
                assert_eq!(starter, Some(*name), "{}", m.name);
            }
        }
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
