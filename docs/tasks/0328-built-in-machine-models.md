# 0328 – Built-in machine models of common makers

| Field | Value |
| --- | --- |
| Issue | #328 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [0327](0327-more-built-in-exercises.md), [0305](0305-add-exercise-sheet.md) |

## Goal

Whoever adds a machine picks "Technogym, Selection 700 Leg Press" from a list, and the app knows which exercises it is for.

## Context

`BUILTIN_MODELS` in `catalog.rs` is empty: [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) allows an entry only with an official maker page as its source. The form for a new machine already searches the catalog, so today it finds nothing.

The tables below were collected on 2026-12-23 from the category pages of the makers. The names are taken from those pages; capitals at gym80 were turned into normal writing, and gym80 models keep their number because several have the same name. The **exercises are our own assignment** from the name, because the pages mostly do not say it. The type of the Matrix machines is concluded from the names; their pages say only "Single-station".

This task needs the exercises of #327, so it starts after it.

## Design

- **215 models** (Technogym 86, gym80 50, Life Fitness 28, Hammer Strength 26, Matrix 25). `BUILTIN_MAKERS` becomes Technogym, gym80, Life Fitness, Hammer Strength, Matrix.
- **Sources:** each group in `catalog.rs` has a comment with the page and the date. Before adding a group, open its page again and compare the names. A name that is not there is left out and listed in "Deviations". Nothing is added from memory.
- **Several exercises:** `CatalogModel::exercise_name` becomes `exercises: &'static [&'static str]`, the first one is the main one. The names are entries of `STARTERS`, which also give the kind and the muscles; `exercise_kind` goes. A machine made from a model gets all its exercises.
- **No weights and no settings:** `weights` stays `None` and `setting_fields` empty, as no page states steps or seat positions. The app learns both from use, as today.
- **The form:** choosing a maker shows its models, grouped by line, with a search field above. The search looks for words in any order in the model and its exercises, German search words included ("beinpresse 700"). Choosing one fills in name and exercises, which can still be changed. A free text stays possible for everything else.
- **After a scan** of an unknown code the same choice is offered. The code belongs to that one machine; nothing is concluded about other codes.
- **The proposed name** is the main exercise with the model as the second line ("Leg press", "Technogym Selection 700 Leg Press").

### Models

#### Technogym: Selection 700 (Selectorized)

- Source: <https://www.technogym.com/en-US/category/selection-700/>

| Model | Exercises |
| --- | --- |
| Selection 700 Low Row | Seated row |
| Selection 700 Leg Press | Leg press |
| Selection 700 Vertical Traction | Lat pulldown |
| Selection 700 Dual Leg Curl / Extension | Leg extension, Leg curl |
| Selection 700 Lat Machine | Lat pulldown |
| Selection 700 Dual Abductor / Adductor | Hip abduction, Hip adduction |
| Selection 700 Abdominal Crunch | Ab crunch machine |
| Selection 700 Lower Back | Back extension |
| Selection 700 Chest Press | Chest press |
| Selection 700 Leg Curl | Leg curl |
| Selection 700 Shoulder Press | Shoulder press |
| Selection 700 Multi Hip | Glute kickback, Hip abduction, Hip adduction |
| Selection 700 Leg Extension | Leg extension |
| Selection 700 Dual Biceps/Triceps | Biceps curl machine, Triceps extension machine |
| Selection 700 Dual Pectoral / Reverse Fly | Pec fly, Rear delt fly |
| Selection 700 Delts Machine | Lateral raise machine |

#### Technogym: Selection 900 (Selectorized)

- Source: <https://www.technogym.com/en-US/category/selection-900/>

| Model | Exercises |
| --- | --- |
| Selection 900 Standing Calf | Standing calf raise |
| Selection 900 Glute Press | Glute kickback |
| Selection 900 Hip Thrust | Hip thrust machine |
| Selection 900 Arm Extension | Triceps extension machine |
| Selection 900 Adductor | Hip adduction |
| Selection 900 Low Row | Seated row |
| Selection 900 Lower Back | Back extension |
| Selection 900 Shoulder Press | Shoulder press |
| Selection 900 Leg Extension | Leg extension |
| Selection 900 Lat Machine | Lat pulldown |
| Selection 900 Pectoral | Pec fly |
| Selection 900 Total Abdominal | Ab crunch machine |
| Selection 900 Rotary Torso | Torso rotation |
| Selection 900 Vertical Traction | Lat pulldown |
| Selection 900 Leg Press | Leg press |
| Selection 900 Prone Leg Curl | Lying leg curl |
| Selection 900 Delts Machine | Lateral raise machine |
| Selection 900 Chest Press | Chest press |
| Selection 900 Arm Curl | Biceps curl machine |
| Selection 900 Abdominal Crunch | Ab crunch machine |
| Selection 900 Leg Curl | Leg curl |
| Selection 900 Reverse Fly | Rear delt fly |

#### Technogym: Artis (Selectorized)

- Source: <https://www.technogym.com/en-US/category/artis/>
- Source: <https://www.technogym.com/en-US/category/selectorized-strength-machines/>

| Model | Exercises |
| --- | --- |
| Artis Lat Machine | Lat pulldown |
| Artis Pectoral | Pec fly |
| Artis Squat | Squat |
| Artis Adductor | Hip adduction |
| Artis Abductor | Hip abduction |
| Artis Leg Press | Leg press |
| Artis Shoulder Press | Shoulder press |
| Artis Chest Press | Chest press |
| Artis Vertical Traction | Lat pulldown |
| Artis Low Row | Seated row |
| Artis Leg Curl | Leg curl |
| Artis Leg Extension | Leg extension |
| Artis Arm Curl | Biceps curl machine |
| Artis Arm Extension | Triceps extension machine |
| Artis Rotary Torso | Torso rotation |
| Artis Lower Back | Back extension |
| Artis Total Abdominal | Ab crunch machine |

#### Technogym: Pure Strength (PlateLoaded)

- Source: <https://www.technogym.com/en-US/category/pure-strength/>

| Model | Exercises |
| --- | --- |
| Pure Strength Hip Thrust | Hip thrust machine |
| Pure Strength Linear Leg Press | Leg press |
| Pure Strength Leg Press | Leg press |
| Pure Strength Hack Squat | Hack squat |
| Pure Strength Belt Squat | Squat |
| Pure Strength Row | Seated row |
| Pure Strength Incline Chest Press | Incline chest press |
| Pure Strength Chest Press | Chest press |
| Pure Strength Shoulder Press | Shoulder press |
| Pure Strength Seated Calf | Seated calf raise |
| Pure Strength Low Row | Seated row |
| Pure Strength Biceps | Biceps curl machine |
| Pure Strength Rear Kick | Glute kickback |
| Pure Strength Pullover | Pullover |
| Pure Strength Seated Dip | Dips |
| Pure Strength Calf | Standing calf raise |
| Pure Strength Leg Extension | Leg extension |
| Pure Strength Standing Leg Curl | Leg curl |
| Pure Strength Standing Abductor | Hip abduction |
| Pure Strength Pulldown | Lat pulldown |
| Pure Strength Wide Chest Press | Chest press |
| Pure Strength Deadlift | Deadlift |

#### Technogym (Other)

- Source: <https://www.technogym.com/en-US/category/excite/>
- Source: <https://www.technogym.com/en-US/category/artis/>

| Model | Exercises |
| --- | --- |
| Excite+ Run | Treadmill |
| Excite+ Bike | Exercise bike |
| Excite+ Synchro | Cross trainer |
| Excite+ Climb | Stair climber |
| Skillrow | Rowing machine |
| Artis Run | Treadmill |
| Artis Bike | Exercise bike |
| Artis Synchro | Cross trainer |
| Artis Climb | Stair climber |

#### gym80 (Selectorized)

- Source: <https://gym80.de/produktserien/weight-stack/> (and /page/2/, /page/3/)
- Source: <https://gym80.de/en/all-products/> (and /page/2/)

| Model | Exercises |
| --- | --- |
| 3016 Seated chest press | Chest press |
| 3020 Lat pulldown machine | Lat pulldown |
| 3040 Seated row machine | Seated row |
| 3039 Seated row without chest support | Seated row |
| 3030 Seated leg press | Leg press |
| 3031 Lying leg press | Leg press |
| 3001 Leg extension | Leg extension |
| 3002 Lying leg curl | Lying leg curl |
| 3003 Seated leg curl | Seated leg curl |
| 3013 Standing leg curl | Leg curl |
| 3032 Shoulder press | Shoulder press |
| 3050 Seithebemaschine | Lateral raise machine |
| 3028 Abduction machine | Hip abduction |
| 3029 Adduction machine | Hip adduction |
| 3022 Butterfly | Pec fly |
| 3021 Butterfly with pads | Pec fly |
| 3025 Butterfly reverse | Rear delt fly |
| 3037 Abdominal machine | Ab crunch machine |
| 3008 Abdominal crunch | Ab crunch machine |
| 3124 Crunchmaschine | Ab crunch machine |
| 3225 Rotationsmaschine | Torso rotation |
| 3007 Lower back machine | Back extension |
| 3038 Lower back machine | Back extension |
| 3018 Standing calf raise machine | Standing calf raise |
| 3027 Seated calf press | Seated calf raise |
| 3004 Kneeling glutes kick | Glute kickback |
| 3005 Gluteus kick radial | Glute kickback |
| 3010 Biceps machine | Biceps curl machine |
| 3011 Triceps extension | Triceps extension machine |
| 3036 Dip machine | Dips |
| 3012N Pull over machine | Pullover |
| 3041 Dual chest press | Chest press |
| 3042 Dual incline chest press | Incline chest press |
| 3043 Dual shoulder press | Shoulder press |
| 3044 Dual lat pulldown | Lat pulldown |
| 3045 Dual seated row | Seated row |
| 3046 Dual leg press | Leg press |

#### gym80 (PlateLoaded)

- Source: <https://gym80.de/produktserien/plate-loaded/> (and /page/2/)

| Model | Exercises |
| --- | --- |
| 4336N Pure Kraft Beinstrecker | Leg extension |
| 4337N Pure Kraft Beinbeuger | Leg curl |
| 4023 Pure Kraft 45 Grad Beinpresse | Leg press |
| 4326 Pure Kraft Brustmaschine Dual | Chest press |
| 4340 Pure Kraft High Row Dual | Seated row |
| 4322 Pure Kraft Rudermaschine sitzend Dual | Seated row |
| 4320 Pure Kraft Schultermaschine Dual | Shoulder press |
| 4038N Pure Kraft Kniebeugemaschine | Squat |
| 4159N Pure Kraft Hackenschmidt | Hack squat |
| 4026 Pure Kraft Wadenmaschine sitzend | Seated calf raise |
| 4341 Pure Kraft Butterfly Dual | Pec fly |
| 4343 Pure Kraft Bauchmuskelmaschine Crunch | Ab crunch machine |

#### gym80 (CableTower)

- Source: <https://gym80.de/produktserien/weight-stack/page/3/>

| Model | Exercises |
| --- | --- |
| 4012 Kabelzug Crossover verstellbar | Cable crossover |

#### Life Fitness: Insignia Series (Selectorized)

- Source: <https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/insignia-series>

| Model | Exercises |
| --- | --- |
| Insignia Series Chest Press | Chest press |
| Insignia Series Pulldown | Lat pulldown |
| Insignia Series Row | Seated row |
| Insignia Series Shoulder Press | Shoulder press |
| Insignia Series Arc Leg Press | Leg press |
| Insignia Series Leg Extension | Leg extension |
| Insignia Series Leg Curl | Leg curl |
| Insignia Series Seated Leg Curl | Seated leg curl |
| Insignia Series Hip Abduction / Adduction | Hip abduction, Hip adduction |
| Insignia Series Pectoral Fly/Rear Deltoid | Pec fly, Rear delt fly |
| Insignia Series Abdominal | Ab crunch machine |
| Insignia Series Back Extension | Back extension |
| Insignia Series Calf Extension | Seated calf raise |
| Insignia Series Glute | Glute kickback |
| Insignia Series Biceps Curl | Biceps curl machine |
| Insignia Series Triceps Press | Triceps extension machine |
| Insignia Series Triceps Extension | Triceps extension machine |
| Insignia Series Lateral Raise | Lateral raise machine |
| Insignia Series Torso Rotation | Torso rotation |
| Insignia Series Assist Dip Chin | Assisted pull-up, Assisted dip |

#### Life Fitness: Axiom Series (Selectorized)

- Source: <https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/axiom-series>

| Model | Exercises |
| --- | --- |
| Axiom Series Chest Press | Chest press |
| Axiom Series Lat Pulldown | Lat pulldown |
| Axiom Series Seated Row | Seated row |
| Axiom Series Shoulder Press | Shoulder press |
| Axiom Series Leg Press | Leg press |
| Axiom Series Leg Extension | Leg extension |
| Axiom Series Leg Curl | Leg curl |
| Axiom Series Hip Abductor Adductor | Hip abduction, Hip adduction |

#### Hammer Strength: Select (Selectorized)

- Source: <https://www.lifefitness.com/en-us/catalog/strength-training/selectorized/hammer-strength-select>

| Model | Exercises |
| --- | --- |
| Select Chest Press | Chest press |
| Select Lat Pulldown | Lat pulldown |
| Select Seated Row | Seated row |
| Select Shoulder Press | Shoulder press |
| Select Seated Leg Press | Leg press |
| Select Leg Extension | Leg extension |
| Select Leg Curl | Leg curl |
| Select Seated Leg Curl | Seated leg curl |
| Select Hip Abduction | Hip abduction |
| Select Hip Adduction | Hip adduction |
| Select Pectoral Fly | Pec fly |
| Select Abdominal Crunch | Ab crunch machine |
| Select Back Extension | Back extension |
| Select Standing Calf | Standing calf raise |
| Select Hip and Glute | Glute kickback |
| Select Biceps Curl | Biceps curl machine |
| Select Triceps Extension | Triceps extension machine |
| Select Assist Dip Chin | Assisted pull-up, Assisted dip |

#### Hammer Strength (PlateLoaded)

- Source: <https://www.lifefitness.com/en-us/catalog/strength-training/plate-loaded/hammer-strength>

| Model | Exercises |
| --- | --- |
| Iso-Lateral Bench Press | Chest press |
| Iso-Lateral Incline Press | Incline chest press |
| Iso-Lateral Front Lat Pulldown | Lat pulldown |
| Iso-Lateral Row | Seated row |
| Iso-Lateral Shoulder Press | Shoulder press |
| Plate Loaded Linear Leg Press | Leg press |
| Plate Loaded Hack Squat | Hack squat |
| Plate Loaded Glute Drive | Hip thrust machine |

#### Matrix: Ultra (Selectorized)

- Source: <https://world.matrixfitness.com/eng/strength/catalog?series=ultra>

| Model | Exercises |
| --- | --- |
| Ultra Converging Chest Press | Chest press |
| Ultra Diverging Lat Pulldown | Lat pulldown |
| Ultra Diverging Seated Row | Seated row |
| Ultra Converging Shoulder Press | Shoulder press |
| Ultra Leg Press | Leg press |
| Ultra Leg Extension | Leg extension |
| Ultra Seated Leg Curl | Seated leg curl |
| Ultra Hip Abductor | Hip abduction |
| Ultra Hip Adductor | Hip adduction |
| Ultra Pec Fly / Rear Delt | Pec fly, Rear delt fly |
| Ultra Abdominal Crunch | Ab crunch machine |
| Ultra Back Extension | Back extension |
| Ultra Calf Extension | Seated calf raise |
| Ultra Glute | Glute kickback |

#### Matrix: Aura (Selectorized)

- Source: <https://world.matrixfitness.com/eng/strength/catalog?series=aura>

| Model | Exercises |
| --- | --- |
| Aura Chest Press | Chest press |
| Aura Lat Pulldown | Lat pulldown |
| Aura Seated Row | Seated row |
| Aura Leg Press | Leg press |

#### Matrix: Versa (Selectorized)

- Source: <https://world.matrixfitness.com/eng/strength/catalog?series=versa>

| Model | Exercises |
| --- | --- |
| Versa Converging Chest Press | Chest press |
| Versa Leg Press / Calf Press | Leg press, Leg press calf raise |
| Versa Hip Abductor / Adductor | Hip abduction, Hip adduction |

#### Matrix: Magnum (PlateLoaded)

- Source: <https://my.matrixfitness.com/eng/strength/catalog?modalities=plate-loaded>

| Model | Exercises |
| --- | --- |
| Magnum Supine Bench Press | Chest press |
| Magnum Lat Pulldown | Lat pulldown |
| Magnum 45-degree Leg Press | Leg press |
| Magnum Hack Squat | Hack squat |

## Acceptance criteria

1. **Given** the catalog, **then** every maker is in `BUILTIN_MAKERS`, every model is unique per maker, has at least one exercise, and each exercise is in `STARTERS`. Check: test
2. **Given** "beinpresse 700" with Technogym, **then** Selection 700 Leg Press is found. Check: test
3. **Given** a new machine, **when** Technogym and "Selection 700 Dual Abductor / Adductor" are chosen, **then** it has Hip abduction and Hip adduction, and both can be logged on it. Check: browser
4. **Given** an unknown QR code, **when** it is scanned and a model chosen, **then** the next scan of the code opens this machine. Check: browser
5. **Given** a machine that is not in the list, **then** it can be made by typing as before. Check: browser
6. **Given** machines saved before this task, **then** they are unchanged. Check: test
7. **Given** 200 %, **then** long model names wrap and are not cut. Check: browser
8. The PR says for each group whether its page was opened and what differed. Check: PR text

## Out of scope

- Recognizing a model from a QR code. No maker publishes the format of its codes; real codes from a gym would be needed.
- Technogym Element+, Life Fitness Optima and single models that were not found on an open maker page.
- Photos and logos of the makers.
- Weight steps and seat positions.

## Deviations

- No name was left out: all 215 were found on the maker's pages on 2026-12-23. Skillrow is on neither page named for "Technogym (Other)"; it was confirmed on Technogym's product page <https://www.technogym.com/en-CA/product/skillrow_DJR0NDT.html>.
- The form: the maker choice moved from "More details" to the top of "Make a new machine". The models open in a sheet with the search field, so that the form stays short. The free fields "Maker" and "Model" stay under "More details".
- A proposed name that is taken in the gym gets a number.
- The second line in the machine list stays "Maker · Model", with the dot it had before.
- The confirm step after a catalog code no longer asks "Measured by", as the starter entries say it.
