# 0327 – More built-in exercises, found in English and German

| Field | Value |
| --- | --- |
| Issue | #327 |
| Related | [0173](0173-core-starter-exercise-suggestions.md), [0301](0301-core-train-without-machine-setup.md), [0305](0305-add-exercise-sheet.md) |

## Goal

Nearly every exercise of a normal gym is in the list, and it is found by its German name as well: "Beinpresse" finds Leg press.

## Context

`STARTERS` in `exercise_catalog.rs` has 42 exercises, and only their English names are searched (`suggest`, `pick_list`). Whoever thinks "Adduktoren" or "Butterfly" finds nothing and makes an own exercise without the right muscle. There is no muscle group for the inner thigh. The names and muscles below are common knowledge from strength training, not taken from a source; the owner can correct them in this file before the task starts.

## Design

- **60 new exercises**, so 102 in total (table 1).
- **Search words:** `StarterExercise` gets `also: &'static [&'static str]` with German names and common synonyms (tables 1 and 2). `suggest`, `pick_list` and `match_name` use them. A hit in the name comes before a hit in `also`. Umlauts can be typed as "ae", "oe", "ue", "ss" or without the dots: "Bankdruecken" and "Bankdrucken" both find Bankdrücken. The same rule applies to own exercises and their aliases.
- **The row shows why it was found:** "Leg press" with "Beinpresse" as its second line, only when the hit was in `also`.
- **The name stays English** when it is added, like the rest of the app.
- **No doubles:** an exercise counts as "in the library" if an own exercise has its name or one of its search words as its name. An own "Beinpresse" hides the built-in Leg press.
- **New built-in muscle group** `adductors`, "Adductors", workout types `legs` and `lower`. It gets the badge color of the other leg muscles and appears wherever built-in groups are listed. An own group with the same name stays as it is. No change of the format version.
- **The list stays short to look at:** without a query the sheet shows what was done recently, then the groups, each with its first 5 entries and "Show all (14)". The first 5 are the ones listed first in `STARTERS`; keep the most common ones at the front.

### Table 1: new

| Name | Muscles | Kind | Measure | Also found as |
| --- | --- | --- | --- | --- |
| Decline bench press | chest, triceps | Barbell | Weight | Negativbankdrücken |
| Dumbbell bench press | chest, triceps, shoulders | Dumbbell | Weight | Kurzhantel-Bankdrücken |
| Incline dumbbell press | chest, shoulders, triceps | Dumbbell | Weight | Schrägbankdrücken Kurzhantel |
| Incline chest press | chest, shoulders, triceps | Machine | Weight | Schrägbankdrücken Maschine |
| Pec fly | chest | Machine | Weight | Butterfly, Pec deck |
| Cable crossover | chest | Machine | Weight | Kabelzug Fliegende, Cable fly |
| Dips | chest, triceps | Other | Weight | Barrenstütz |
| Assisted dip | chest, triceps | Machine | Weight | Dip-Maschine, unterstützte Dips |
| Dumbbell shoulder press | shoulders, triceps | Dumbbell | Weight | Schulterdrücken Kurzhantel |
| Arnold press | shoulders, triceps | Dumbbell | Weight | Arnold-Drücken |
| Lateral raise machine | shoulders | Machine | Weight | Seitheben Maschine |
| Cable lateral raise | shoulders | Machine | Weight | Seitheben Kabel |
| Front raise | shoulders | Dumbbell | Weight | Frontheben |
| Face pull | shoulders, back | Machine | Weight | Gesichtsziehen |
| Upright row | shoulders, back | Barbell | Weight | Aufrechtes Rudern |
| Shrug | back | Dumbbell | Weight | Schulterheben, Nackenheben |
| Assisted pull-up | back, biceps | Machine | Weight | Klimmzugmaschine, unterstützter Klimmzug |
| Chin-up | back, biceps | Other | Weight | Klimmzug Untergriff |
| Close-grip pulldown | back, biceps | Machine | Weight | Latzug eng |
| Cable row | back, biceps | Machine | Weight | Kabelrudern, Rudern am Kabel |
| T-bar row | back, biceps | Barbell | Weight | T-Hantel-Rudern |
| Straight-arm pulldown | back | Machine | Weight | Überzüge am Kabel, Latdrücken |
| Pullover | back, chest | Machine | Weight | Überzüge |
| Good morning | hamstrings, back, glutes | Barbell | Weight | Rumpfheben mit Langhantel |
| Preacher curl | biceps | Barbell | Weight | Scottcurl, Larry-Scott-Curl |
| Biceps curl machine | biceps | Machine | Weight | Bizepsmaschine, Armbeuger |
| Cable curl | biceps | Machine | Weight | Bizepscurl Kabel |
| Concentration curl | biceps | Dumbbell | Weight | Konzentrationscurl |
| Triceps extension machine | triceps | Machine | Weight | Trizepsmaschine, Armstrecker |
| Overhead triceps extension | triceps | Dumbbell | Weight | Trizepsstrecken über Kopf, French press |
| Triceps kickback | triceps | Dumbbell | Weight | Trizeps-Kickback |
| Close-grip bench press | triceps, chest | Barbell | Weight | Enges Bankdrücken |
| Reverse curl | forearms, biceps | Barbell | Weight | Curl Obergriff |
| Farmer's walk | forearms, core | Dumbbell | Weight | Farmers Walk, Koffertragen |
| Front squat | quads, glutes, core | Barbell | Weight | Frontkniebeuge |
| Goblet squat | quads, glutes | Dumbbell | Weight | Goblet-Kniebeuge |
| Hack squat | quads, glutes | Machine | Weight | Hackenschmidt, Hackenschmidt-Kniebeuge |
| Smith machine squat | quads, glutes, hamstrings | Machine | Weight | Multipresse Kniebeuge |
| Bulgarian split squat | quads, glutes | Dumbbell | Weight | Bulgarische Kniebeuge, Split-Kniebeuge |
| Step-up | quads, glutes | Dumbbell | Weight | Aufsteiger, Box-Step |
| Lying leg curl | hamstrings | Machine | Weight | Beinbeuger liegend |
| Seated leg curl | hamstrings | Machine | Weight | Beinbeuger sitzend |
| Hip adduction | adductors | Machine | Weight | Adduktoren, Adduktorenmaschine, Oberschenkel innen |
| Glute bridge | glutes, hamstrings | Other | Weight | Beckenheben |
| Hip thrust machine | glutes, hamstrings | Machine | Weight | Hüftstoß-Maschine, Glute drive |
| Leg press calf raise | calves | Machine | Weight | Wadenheben an der Beinpresse |
| Ab crunch machine | core | Machine | Weight | Bauchmaschine, Bauchpresse |
| Torso rotation | core | Machine | Weight | Rumpfrotation, Rotationsmaschine, schräge Bauchmuskeln |
| Russian twist | core | Other | Weight | Russischer Twist |
| Hanging knee raise | core | Other | Weight | Knieheben hängend |
| Sit-up | core | Other | Weight | Rumpfbeuge |
| Side plank | core | Other | Duration | Seitstütz |
| Dead bug | core | Other | Weight | Käfer |
| Kettlebell swing | glutes, hamstrings, back | Other | Weight | Kettlebell-Schwung |
| Stair climber | cardio, glutes | Machine | Duration | Treppensteiger, Stepper, Stairmaster |
| Spinning bike | cardio, quads | Machine | Duration | Indoor Cycling, Spinning |
| Recumbent bike | cardio, quads | Machine | Duration | Liegeergometer, Liegerad |
| Air bike | cardio | Machine | Duration | Assault Bike |
| Ski erg | cardio, back | Machine | Duration | Skiergometer |
| Jump rope | cardio, calves | Other | Duration | Seilspringen, Springseil |

### Table 2: search words for the existing ones

| Name | Also found as |
| --- | --- |
| Bench press | Bankdrücken |
| Incline bench press | Schrägbankdrücken |
| Chest press | Brustpresse |
| Dumbbell fly | Fliegende Kurzhantel |
| Push-up | Liegestütz |
| Overhead press | Überkopfdrücken, Military press |
| Shoulder press | Schulterpresse, Schulterdrücken |
| Lateral raise | Seitheben |
| Rear delt fly | Reverse Butterfly, hintere Schulter |
| Triceps pushdown | Trizepsdrücken am Kabel |
| Triceps dip | Trizeps-Dips |
| Skull crusher | Stirndrücken |
| Lat pulldown | Latzug, Latziehen |
| Pull-up | Klimmzug |
| Seated row | Rudermaschine Kraft, Rudern sitzend |
| Barbell row | Langhantelrudern, vorgebeugtes Rudern |
| Dumbbell row | Kurzhantelrudern |
| Deadlift | Kreuzheben |
| Back extension | Rückenstrecker, Hyperextension |
| Biceps curl | Bizepscurl Kurzhantel |
| Barbell curl | Bizepscurl Langhantel |
| Hammer curl | Hammercurl |
| Wrist curl | Handgelenkcurl, Unterarmcurl |
| Squat | Kniebeuge |
| Leg press | Beinpresse |
| Leg extension | Beinstrecker |
| Leg curl | Beinbeuger |
| Romanian deadlift | Rumänisches Kreuzheben |
| Lunge | Ausfallschritt |
| Hip thrust | Hüftstoß |
| Glute kickback | Gesäßmaschine, Po-Kickback |
| Hip abduction | Abduktoren, Abduktorenmaschine, Oberschenkel außen |
| Standing calf raise | Wadenheben stehend, Wadenmaschine |
| Seated calf raise | Wadenheben sitzend |
| Crunch | Bauchpresse Boden |
| Plank | Unterarmstütz |
| Cable crunch | Crunch am Kabel |
| Leg raise | Beinheben |
| Treadmill | Laufband |
| Rowing machine | Ruderergometer, Rudergerät |
| Cross trainer | Crosstrainer, Ellipsentrainer |
| Exercise bike | Fahrradergometer, Heimtrainer |

## Acceptance criteria

1. **Given** the list, **then** it has 102 entries, every name is unique, every muscle key exists, and no search word equals the name of another exercise. Check: test
2. **Given** the query "beinpresse", "Beinpr" or "adduktoren", **then** Leg press or Hip adduction is the first hit. Check: test and browser
3. **Given** "bankdruecken", "bankdrucken" and "Bankdrücken", **then** all three give the same result. Check: test
4. **Given** "press", **then** names with "press" come before hits in search words. Check: test
5. **Given** an own exercise called "Beinpresse", **then** Leg press is not offered as well. Check: test
6. **Given** Hip adduction in a workout, **then** the summary and the trends count it under Adductors. Check: test and browser
7. **Given** no query, **then** each group shows at most 5 exercises and "Show all" opens the rest. Check: browser
8. **Given** 200 %, **then** the German second line wraps and is not cut. Check: browser

## Out of scope

- A German user interface.
- Pictures or instructions for the exercises.
- Merging exercises that already exist twice.

## Deviations

- "The badge color of the other leg muscles": there is none. A badge's color comes from the exercise name, not from the muscle, so nothing was added for it.
- Order inside a group: own exercises that are no built-in one come first, by name, then everything in the order of `STARTERS` (the 42 old ones, then table 1 as listed). Before, a group was sorted by name. So a common new exercise such as Pec fly is behind "Show all".
- An own exercise that counts as a built-in one is also found by that exercise's name and search words: an own "Beinpresse" is found by "leg press".
- The search on the Exercises screen follows the same rules as the sheet.
- `MenuRow`'s second line now breaks long words.
