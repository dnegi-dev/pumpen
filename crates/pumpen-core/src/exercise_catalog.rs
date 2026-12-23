//! Starter exercises: a static list of common exercises that pre-fills a new exercise. Task #173.
//!
//! The list is only read for suggestions; nothing is stored from it unless the owner picks an
//! entry. Muscles are built-in muscle keys, the first is the primary one.

use crate::exercise::Exercise;
use crate::kinds::{ExerciseKind, Measure};

/// Most suggestions returned for one query.
pub const MAX_SUGGESTIONS: usize = 5;

/// One common exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StarterExercise {
    pub name: &'static str,
    pub muscles: &'static [&'static str],
    pub kind: ExerciseKind,
    pub measure: Measure,
    /// German names and common synonyms it is also found by.
    pub also: &'static [&'static str],
}

/// The starter list. The order counts: a muscle group shows its first entries first, so the
/// most common ones are at the front.
pub const STARTERS: [StarterExercise; 102] = [
    StarterExercise {
        name: "Bench press",
        muscles: &["chest", "triceps", "shoulders"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Bankdrücken"],
    },
    StarterExercise {
        name: "Incline bench press",
        muscles: &["chest", "shoulders", "triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Schrägbankdrücken"],
    },
    StarterExercise {
        name: "Chest press",
        muscles: &["chest", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Brustpresse"],
    },
    StarterExercise {
        name: "Dumbbell fly",
        muscles: &["chest"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Fliegende Kurzhantel"],
    },
    StarterExercise {
        name: "Push-up",
        muscles: &["chest", "triceps", "shoulders"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Liegestütz"],
    },
    StarterExercise {
        name: "Overhead press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Überkopfdrücken", "Military press"],
    },
    StarterExercise {
        name: "Shoulder press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Schulterpresse", "Schulterdrücken"],
    },
    StarterExercise {
        name: "Lateral raise",
        muscles: &["shoulders"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Seitheben"],
    },
    StarterExercise {
        name: "Rear delt fly",
        muscles: &["shoulders", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Reverse Butterfly", "hintere Schulter"],
    },
    StarterExercise {
        name: "Triceps pushdown",
        muscles: &["triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Trizepsdrücken am Kabel"],
    },
    StarterExercise {
        name: "Triceps dip",
        muscles: &["triceps", "chest"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Trizeps-Dips"],
    },
    StarterExercise {
        name: "Skull crusher",
        muscles: &["triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Stirndrücken"],
    },
    StarterExercise {
        name: "Lat pulldown",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Latzug", "Latziehen"],
    },
    StarterExercise {
        name: "Pull-up",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Klimmzug"],
    },
    StarterExercise {
        name: "Seated row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Rudermaschine Kraft", "Rudern sitzend"],
    },
    StarterExercise {
        name: "Barbell row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Langhantelrudern", "vorgebeugtes Rudern"],
    },
    StarterExercise {
        name: "Dumbbell row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Kurzhantelrudern"],
    },
    StarterExercise {
        name: "Deadlift",
        muscles: &["back", "hamstrings", "glutes"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Kreuzheben"],
    },
    StarterExercise {
        name: "Back extension",
        muscles: &["back", "glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Rückenstrecker", "Hyperextension"],
    },
    StarterExercise {
        name: "Biceps curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Bizepscurl Kurzhantel"],
    },
    StarterExercise {
        name: "Barbell curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Bizepscurl Langhantel"],
    },
    StarterExercise {
        name: "Hammer curl",
        muscles: &["biceps", "forearms"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Hammercurl"],
    },
    StarterExercise {
        name: "Wrist curl",
        muscles: &["forearms"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Handgelenkcurl", "Unterarmcurl"],
    },
    StarterExercise {
        name: "Squat",
        muscles: &["quads", "glutes", "hamstrings"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Kniebeuge"],
    },
    StarterExercise {
        name: "Leg press",
        muscles: &["quads", "glutes", "hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Beinpresse"],
    },
    StarterExercise {
        name: "Leg extension",
        muscles: &["quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Beinstrecker"],
    },
    StarterExercise {
        name: "Leg curl",
        muscles: &["hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Beinbeuger"],
    },
    StarterExercise {
        name: "Romanian deadlift",
        muscles: &["hamstrings", "glutes", "back"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Rumänisches Kreuzheben"],
    },
    StarterExercise {
        name: "Lunge",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Ausfallschritt"],
    },
    StarterExercise {
        name: "Hip thrust",
        muscles: &["glutes", "hamstrings"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Hüftstoß"],
    },
    StarterExercise {
        name: "Glute kickback",
        muscles: &["glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Gesäßmaschine", "Po-Kickback"],
    },
    StarterExercise {
        name: "Hip abduction",
        muscles: &["glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Abduktoren", "Abduktorenmaschine", "Oberschenkel außen"],
    },
    StarterExercise {
        name: "Standing calf raise",
        muscles: &["calves"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Wadenheben stehend", "Wadenmaschine"],
    },
    StarterExercise {
        name: "Seated calf raise",
        muscles: &["calves"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Wadenheben sitzend"],
    },
    StarterExercise {
        name: "Crunch",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Bauchpresse Boden"],
    },
    StarterExercise {
        name: "Plank",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Duration,
        also: &["Unterarmstütz"],
    },
    StarterExercise {
        name: "Cable crunch",
        muscles: &["core"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Crunch am Kabel"],
    },
    StarterExercise {
        name: "Leg raise",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Beinheben"],
    },
    StarterExercise {
        name: "Treadmill",
        muscles: &["cardio"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Laufband"],
    },
    StarterExercise {
        name: "Rowing machine",
        muscles: &["cardio", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Ruderergometer", "Rudergerät"],
    },
    StarterExercise {
        name: "Cross trainer",
        muscles: &["cardio"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Crosstrainer", "Ellipsentrainer"],
    },
    StarterExercise {
        name: "Exercise bike",
        muscles: &["cardio", "quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Fahrradergometer", "Heimtrainer"],
    },
    StarterExercise {
        name: "Decline bench press",
        muscles: &["chest", "triceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Negativbankdrücken"],
    },
    StarterExercise {
        name: "Dumbbell bench press",
        muscles: &["chest", "triceps", "shoulders"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Kurzhantel-Bankdrücken"],
    },
    StarterExercise {
        name: "Incline dumbbell press",
        muscles: &["chest", "shoulders", "triceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Schrägbankdrücken Kurzhantel"],
    },
    StarterExercise {
        name: "Incline chest press",
        muscles: &["chest", "shoulders", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Schrägbankdrücken Maschine"],
    },
    StarterExercise {
        name: "Pec fly",
        muscles: &["chest"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Butterfly", "Pec deck"],
    },
    StarterExercise {
        name: "Cable crossover",
        muscles: &["chest"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Kabelzug Fliegende", "Cable fly"],
    },
    StarterExercise {
        name: "Dips",
        muscles: &["chest", "triceps"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Barrenstütz"],
    },
    StarterExercise {
        name: "Assisted dip",
        muscles: &["chest", "triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Dip-Maschine", "unterstützte Dips"],
    },
    StarterExercise {
        name: "Dumbbell shoulder press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Schulterdrücken Kurzhantel"],
    },
    StarterExercise {
        name: "Arnold press",
        muscles: &["shoulders", "triceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Arnold-Drücken"],
    },
    StarterExercise {
        name: "Lateral raise machine",
        muscles: &["shoulders"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Seitheben Maschine"],
    },
    StarterExercise {
        name: "Cable lateral raise",
        muscles: &["shoulders"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Seitheben Kabel"],
    },
    StarterExercise {
        name: "Front raise",
        muscles: &["shoulders"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Frontheben"],
    },
    StarterExercise {
        name: "Face pull",
        muscles: &["shoulders", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Gesichtsziehen"],
    },
    StarterExercise {
        name: "Upright row",
        muscles: &["shoulders", "back"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Aufrechtes Rudern"],
    },
    StarterExercise {
        name: "Shrug",
        muscles: &["back"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Schulterheben", "Nackenheben"],
    },
    StarterExercise {
        name: "Assisted pull-up",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Klimmzugmaschine", "unterstützter Klimmzug"],
    },
    StarterExercise {
        name: "Chin-up",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Klimmzug Untergriff"],
    },
    StarterExercise {
        name: "Close-grip pulldown",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Latzug eng"],
    },
    StarterExercise {
        name: "Cable row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Kabelrudern", "Rudern am Kabel"],
    },
    StarterExercise {
        name: "T-bar row",
        muscles: &["back", "biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["T-Hantel-Rudern"],
    },
    StarterExercise {
        name: "Straight-arm pulldown",
        muscles: &["back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Überzüge am Kabel", "Latdrücken"],
    },
    StarterExercise {
        name: "Pullover",
        muscles: &["back", "chest"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Überzüge"],
    },
    StarterExercise {
        name: "Good morning",
        muscles: &["hamstrings", "back", "glutes"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Rumpfheben mit Langhantel"],
    },
    StarterExercise {
        name: "Preacher curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Scottcurl", "Larry-Scott-Curl"],
    },
    StarterExercise {
        name: "Biceps curl machine",
        muscles: &["biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Bizepsmaschine", "Armbeuger"],
    },
    StarterExercise {
        name: "Cable curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Bizepscurl Kabel"],
    },
    StarterExercise {
        name: "Concentration curl",
        muscles: &["biceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Konzentrationscurl"],
    },
    StarterExercise {
        name: "Triceps extension machine",
        muscles: &["triceps"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Trizepsmaschine", "Armstrecker"],
    },
    StarterExercise {
        name: "Overhead triceps extension",
        muscles: &["triceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Trizepsstrecken über Kopf", "French press"],
    },
    StarterExercise {
        name: "Triceps kickback",
        muscles: &["triceps"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Trizeps-Kickback"],
    },
    StarterExercise {
        name: "Close-grip bench press",
        muscles: &["triceps", "chest"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Enges Bankdrücken"],
    },
    StarterExercise {
        name: "Reverse curl",
        muscles: &["forearms", "biceps"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Curl Obergriff"],
    },
    StarterExercise {
        name: "Farmer's walk",
        muscles: &["forearms", "core"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Farmers Walk", "Koffertragen"],
    },
    StarterExercise {
        name: "Front squat",
        muscles: &["quads", "glutes", "core"],
        kind: ExerciseKind::Barbell,
        measure: Measure::Weight,
        also: &["Frontkniebeuge"],
    },
    StarterExercise {
        name: "Goblet squat",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Goblet-Kniebeuge"],
    },
    StarterExercise {
        name: "Hack squat",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Hackenschmidt", "Hackenschmidt-Kniebeuge"],
    },
    StarterExercise {
        name: "Smith machine squat",
        muscles: &["quads", "glutes", "hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Multipresse Kniebeuge"],
    },
    StarterExercise {
        name: "Bulgarian split squat",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Bulgarische Kniebeuge", "Split-Kniebeuge"],
    },
    StarterExercise {
        name: "Step-up",
        muscles: &["quads", "glutes"],
        kind: ExerciseKind::Dumbbell,
        measure: Measure::Weight,
        also: &["Aufsteiger", "Box-Step"],
    },
    StarterExercise {
        name: "Lying leg curl",
        muscles: &["hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Beinbeuger liegend"],
    },
    StarterExercise {
        name: "Seated leg curl",
        muscles: &["hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Beinbeuger sitzend"],
    },
    StarterExercise {
        name: "Hip adduction",
        muscles: &["adductors"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Adduktoren", "Adduktorenmaschine", "Oberschenkel innen"],
    },
    StarterExercise {
        name: "Glute bridge",
        muscles: &["glutes", "hamstrings"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Beckenheben"],
    },
    StarterExercise {
        name: "Hip thrust machine",
        muscles: &["glutes", "hamstrings"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Hüftstoß-Maschine", "Glute drive"],
    },
    StarterExercise {
        name: "Leg press calf raise",
        muscles: &["calves"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Wadenheben an der Beinpresse"],
    },
    StarterExercise {
        name: "Ab crunch machine",
        muscles: &["core"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Bauchmaschine", "Bauchpresse"],
    },
    StarterExercise {
        name: "Torso rotation",
        muscles: &["core"],
        kind: ExerciseKind::Machine,
        measure: Measure::Weight,
        also: &["Rumpfrotation", "Rotationsmaschine", "schräge Bauchmuskeln"],
    },
    StarterExercise {
        name: "Russian twist",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Russischer Twist"],
    },
    StarterExercise {
        name: "Hanging knee raise",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Knieheben hängend"],
    },
    StarterExercise {
        name: "Sit-up",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Rumpfbeuge"],
    },
    StarterExercise {
        name: "Side plank",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Duration,
        also: &["Seitstütz"],
    },
    StarterExercise {
        name: "Dead bug",
        muscles: &["core"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Käfer"],
    },
    StarterExercise {
        name: "Kettlebell swing",
        muscles: &["glutes", "hamstrings", "back"],
        kind: ExerciseKind::Other,
        measure: Measure::Weight,
        also: &["Kettlebell-Schwung"],
    },
    StarterExercise {
        name: "Stair climber",
        muscles: &["cardio", "glutes"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Treppensteiger", "Stepper", "Stairmaster"],
    },
    StarterExercise {
        name: "Spinning bike",
        muscles: &["cardio", "quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Indoor Cycling", "Spinning"],
    },
    StarterExercise {
        name: "Recumbent bike",
        muscles: &["cardio", "quads"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Liegeergometer", "Liegerad"],
    },
    StarterExercise {
        name: "Air bike",
        muscles: &["cardio"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Assault Bike"],
    },
    StarterExercise {
        name: "Ski erg",
        muscles: &["cardio", "back"],
        kind: ExerciseKind::Machine,
        measure: Measure::Duration,
        also: &["Skiergometer"],
    },
    StarterExercise {
        name: "Jump rope",
        muscles: &["cardio", "calves"],
        kind: ExerciseKind::Other,
        measure: Measure::Duration,
        also: &["Seilspringen", "Springseil"],
    },
];

fn words(name: &str) -> impl Iterator<Item = &str> {
    name.split(|c: char| c.is_whitespace() || c == '-')
        .filter(|w| !w.is_empty())
}

/// `text` as the search compares it: lower case, without surrounding spaces, umlauts without
/// their dots. "ae", "oe" and "ue" count like the umlaut they replace, "ß" like "ss".
pub fn fold(text: &str) -> String {
    let mut folded = String::new();
    for c in text.trim().to_lowercase().chars() {
        match c {
            'ä' => folded.push('a'),
            'ö' => folded.push('o'),
            'ü' => folded.push('u'),
            'ß' => folded.push_str("ss"),
            c => folded.push(c),
        }
    }
    folded
        .replace("ae", "a")
        .replace("oe", "o")
        .replace("ue", "u")
}

/// How well a query hits a name or a search word; a smaller value is better. A hit in the name
/// comes before one in the search words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Hit {
    Start,
    Word,
    Inside,
    AlsoStart,
    AlsoWord,
    AlsoInside,
}

/// The best hit of the folded query `q` in `name` or `also`, with the search word that was hit
/// when the name was not.
pub(crate) fn hit<'a>(
    q: &str,
    name: &str,
    also: impl IntoIterator<Item = &'a str>,
) -> Option<(Hit, Option<&'a str>)> {
    let rank = |text: &str| {
        let text = fold(text);
        if text.starts_with(q) {
            Some(0)
        } else if words(&text).any(|w| w.starts_with(q)) {
            Some(1)
        } else {
            text.contains(q).then_some(2)
        }
    };
    if let Some(at) = rank(name) {
        return Some(([Hit::Start, Hit::Word, Hit::Inside][at], None));
    }
    also.into_iter()
        .filter_map(|word| rank(word).map(|at| (at, word)))
        .min_by_key(|(at, _)| *at)
        .map(|(at, word)| {
            let hit = [Hit::AlsoStart, Hit::AlsoWord, Hit::AlsoInside][at];
            (hit, Some(word))
        })
}

/// Whether an own exercise counts as this starter: it has its name or one of its search words as
/// its name.
pub(crate) fn is_named(starter: &StarterExercise, name: &str) -> bool {
    let name = fold(name);
    fold(starter.name) == name || starter.also.iter().any(|a| fold(a) == name)
}

/// The words an own exercise is also found by: its aliases and, when it counts as a starter, that
/// starter's name and search words.
pub(crate) fn own_words(exercise: &Exercise) -> Vec<&str> {
    let mut list: Vec<&str> = exercise.aliases.iter().map(String::as_str).collect();
    if let Some(starter) = match_name(&exercise.name) {
        list.push(starter.name);
        list.extend(starter.also);
    }
    list
}

/// Whether an own exercise is found by `query`. An empty query finds every one.
pub fn finds(query: &str, exercise: &Exercise) -> bool {
    let q = fold(query);
    q.is_empty() || hit(&q, &exercise.name, own_words(exercise)).is_some()
}

/// The search word `query` found the starter by, when its name does not match.
pub fn found_by(query: &str, starter: &StarterExercise) -> Option<&'static str> {
    let q = fold(query);
    hit(&q, starter.name, starter.also.iter().copied()).and_then(|(_, word)| word)
}

/// Starter exercises whose name or search word, or a word of one, starts with `query` (see
/// [`fold`]), without those a live exercise in `existing` counts as. Hits in the name come first,
/// those at its start before the others. At most [`MAX_SUGGESTIONS`]; an empty query gives none.
pub fn suggest(query: &str, existing: &[Exercise]) -> Vec<&'static StarterExercise> {
    let q = fold(query);
    if q.is_empty() {
        return Vec::new();
    }
    let taken = |starter: &StarterExercise| {
        existing
            .iter()
            .any(|e| !e.meta.is_deleted() && is_named(starter, &e.name))
    };
    let mut hits: Vec<(Hit, &'static StarterExercise)> = STARTERS
        .iter()
        .filter(|s| !taken(s))
        .filter_map(|s| {
            let (hit, _) = hit(&q, s.name, s.also.iter().copied())?;
            (!matches!(hit, Hit::Inside | Hit::AlsoInside)).then_some((hit, s))
        })
        .collect();
    hits.sort_by_key(|(hit, _)| *hit);
    hits.into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, s)| s)
        .collect()
}

/// The starter entry with this name, or else with this search word (see [`fold`]).
pub fn match_name(name: &str) -> Option<&'static StarterExercise> {
    let name = fold(name);
    STARTERS
        .iter()
        .find(|s| fold(s.name) == name)
        .or_else(|| STARTERS.iter().find(|s| is_named(s, &name)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::muscle::BUILTIN;
    use crate::record::{RecordId, RecordMeta, Timestamp};

    fn exercise(name: &str) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(name), Timestamp(1)),
            name: name.into(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: vec![],
            workout_types: vec![],
        }
    }

    #[test]
    fn the_list_has_102_unique_entries_with_built_in_muscles() {
        assert_eq!(STARTERS.len(), 102);
        let mut names: Vec<String> = STARTERS.iter().map(|s| fold(s.name)).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), STARTERS.len());
        for s in &STARTERS {
            assert!(!s.muscles.is_empty() && s.muscles.len() <= 3, "{}", s.name);
            for key in s.muscles {
                assert!(BUILTIN.iter().any(|b| b.key == *key), "{}: {key}", s.name);
            }
            assert!(!s.also.is_empty(), "{}", s.name);
            for word in s.also {
                let other = STARTERS
                    .iter()
                    .find(|o| o.name != s.name && fold(o.name) == fold(word));
                assert!(other.is_none(), "{}: {word}", s.name);
            }
        }
        let bench = match_name("bench press").unwrap();
        assert_eq!(bench.muscles, ["chest", "triceps", "shoulders"]);
        assert_eq!(bench.kind, ExerciseKind::Barbell);
        let chest = match_name("Chest press").unwrap();
        assert_eq!(chest.muscles, ["chest", "triceps"]);
        assert_eq!(chest.kind, ExerciseKind::Machine);
        let treadmill = match_name("Treadmill").unwrap();
        assert_eq!(treadmill.muscles, ["cardio"]);
        assert_eq!(treadmill.measure, Measure::Duration);
        for name in [
            "Lat pulldown",
            "Seated row",
            "Leg press",
            "Leg extension",
            "Leg curl",
        ] {
            assert!(match_name(name).is_some(), "{name}");
        }
    }

    #[test]
    fn suggest_matches_the_name_or_a_word_ignoring_case_and_spaces() {
        let names = |q: &str| -> Vec<&str> { suggest(q, &[]).iter().map(|s| s.name).collect() };
        assert_eq!(
            names("  LAT ")[..4],
            [
                "Lateral raise",
                "Lat pulldown",
                "Lateral raise machine",
                "Cable lateral raise"
            ]
        );
        assert_eq!(names("pull")[..2], ["Pull-up", "Pullover"]);
        // "press" starts a word of several names; names starting with it would come first.
        let press = names("press");
        assert_eq!(press.len(), MAX_SUGGESTIONS);
        assert!(press.iter().all(|n| n.to_lowercase().contains("press")));
        assert_eq!(names("pres").first(), Some(&"Bench press"));
        assert_eq!(names("zzz"), Vec::<&str>::new());
    }

    #[test]
    fn names_that_start_with_the_query_come_first_and_the_list_is_cut_at_five() {
        let found = suggest("p", &[]);
        assert_eq!(found.len(), MAX_SUGGESTIONS);
        assert!(found[0].name.to_lowercase().starts_with('p'));
        let by_name: Vec<bool> = found
            .iter()
            .map(|s| s.name.to_lowercase().starts_with('p'))
            .collect();
        let first_word_hit = by_name.iter().position(|b| !b).unwrap_or(by_name.len());
        assert!(by_name[first_word_hit..].iter().all(|b| !b));
    }

    #[test]
    fn existing_live_exercises_are_left_out_but_deleted_ones_are_not() {
        let live = exercise("leg press");
        let found: Vec<_> = suggest("leg ", std::slice::from_ref(&live))
            .iter()
            .map(|s| s.name)
            .collect();
        assert!(!found.contains(&"Leg press"));
        assert!(found.contains(&"Leg curl"));
        let mut gone = exercise("Leg press");
        gone.meta.soft_delete(Timestamp(2));
        let found: Vec<_> = suggest("leg ", &[gone]).iter().map(|s| s.name).collect();
        assert!(found.contains(&"Leg press"));
    }

    #[test]
    fn german_names_find_the_exercise_first() {
        for (query, name) in [
            ("beinpresse", "Leg press"),
            ("Beinpr", "Leg press"),
            ("adduktoren", "Hip adduction"),
        ] {
            assert_eq!(suggest(query, &[])[0].name, name, "{query}");
        }
        let leg_press = match_name("Leg press").unwrap();
        assert_eq!(found_by("beinpr", leg_press), Some("Beinpresse"));
        assert_eq!(found_by("leg", leg_press), None);
    }

    #[test]
    fn umlauts_can_be_typed_in_three_ways() {
        let names = |q: &str| -> Vec<&str> { suggest(q, &[]).iter().map(|s| s.name).collect() };
        let dotted = names("Bankdrücken");
        assert_eq!(dotted[0], "Bench press");
        assert_eq!(names("bankdruecken"), dotted);
        assert_eq!(names("bankdrucken"), dotted);
        assert_eq!(fold("Gesäß"), fold("Gesaess"));
        let mut own = exercise("Nackenziehen");
        own.aliases = vec!["Überzug".into()];
        assert!(finds("ueberz", &own));
        assert!(finds("uberz", &own));
        assert!(!finds("curl", &own));
    }

    #[test]
    fn hits_in_the_name_come_before_hits_in_search_words() {
        let found = suggest("press", &[]);
        assert!(
            found
                .iter()
                .all(|s| s.name.to_lowercase().contains("press"))
        );
    }

    #[test]
    fn an_own_exercise_with_a_search_word_as_its_name_counts_as_the_starter() {
        let own = exercise("Beinpresse");
        let found = suggest("leg press", std::slice::from_ref(&own));
        assert!(!found.iter().any(|s| s.name == "Leg press"));
        assert!(finds("leg press", &own));
    }

    #[test]
    fn an_empty_query_suggests_nothing() {
        assert!(suggest("", &[]).is_empty());
        assert!(suggest("   ", &[]).is_empty());
    }

    #[test]
    fn match_name_finds_an_existing_exercise_by_its_name() {
        let existing = exercise("  BENCH PRESS ");
        let entry = match_name(&existing.name).unwrap();
        assert_eq!(entry.name, "Bench press");
        assert_eq!(match_name("Made up lift"), None);
    }
}
