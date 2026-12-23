//! Machines and identification (ADR 0007, ADR 0008). Owned by task #34.
//!
//! A scanned QR text or a typed machine number becomes a known machine, a copy of a machine
//! from another gym, a catalog pre-fill, or a request to link the identifier once.

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, CatalogKind, CatalogModel};
use crate::exercise_catalog::match_name;
use crate::kinds::{ExerciseKind, MachineType};
use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordId, RecordMeta, stores};
use crate::settings::{SettingField, SettingKind};
use crate::units::Grams;
use crate::weights::{WeightList, default_weights, generate_kg};

/// A way to recognize a machine. QR text and machine number are different identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Identifier {
    /// Text decoded from a QR code.
    QrText(String),
    /// A number (or short code) printed on the machine.
    Number(String),
}

impl Identifier {
    /// Trims the text. QR text stays exact otherwise; a number keeps its case here and is
    /// compared ignoring case by [`Identifier::equals_normalized`].
    pub fn normalized(self) -> Identifier {
        match self {
            Identifier::QrText(t) => Identifier::QrText(t.trim().to_string()),
            Identifier::Number(n) => Identifier::Number(n.trim().to_string()),
        }
    }

    /// Whether both are the same kind and equal after trimming; numbers ignore case.
    pub fn equals_normalized(&self, other: &Identifier) -> bool {
        match (self, other) {
            (Identifier::QrText(a), Identifier::QrText(b)) => a.trim() == b.trim(),
            (Identifier::Number(a), Identifier::Number(b)) => {
                a.trim().to_lowercase() == b.trim().to_lowercase()
            }
            _ => false,
        }
    }
}

/// A machine in one gym.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Machine {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub gym: RecordId,
    pub name: String,
    #[serde(default)]
    pub maker: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    pub machine_type: MachineType,
    #[serde(default)]
    pub exercises: Vec<RecordId>,
    #[serde(default)]
    pub identifiers: Vec<Identifier>,
    pub weights: WeightList,
    #[serde(default)]
    pub setting_fields: Vec<SettingField>,
    #[serde(default)]
    pub per_exercise_only: bool,
    #[serde(default)]
    pub aliases: Vec<String>,
}

impl crate::person::Named for Machine {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Record for Machine {
    const STORE: &'static str = stores::MACHINES;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl Machine {
    fn has_identifier(&self, identifier: &Identifier) -> bool {
        self.identifiers
            .iter()
            .any(|i| i.equals_normalized(identifier))
    }
}

/// What the user scanned or typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scanned {
    Qr(String),
    Number(String),
}

/// A machine that is not saved yet; the screen confirms it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachineDraft {
    pub machine: Machine,
}

/// The result of [`identify`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Identification {
    /// A live machine of the active gym.
    Known(RecordId),
    /// A copy of a machine of another gym with the same QR text.
    CopyFromOtherGym(MachineDraft),
    /// A pre-fill from the catalog.
    FromCatalog(MachineDraft),
    /// Nothing matched: link the identifier to a machine once.
    LinkOnce,
}

/// Why an identifier could not be linked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    /// Another live machine in the same gym already has it.
    AlreadyLinked(RecordId),
}

impl std::fmt::Display for LinkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LinkError::AlreadyLinked(id) => {
                write!(f, "identifier already linked to machine {}", id.as_str())
            }
        }
    }
}

impl std::error::Error for LinkError {}

/// Fresh ids for the setting fields; deleted fields are not copied.
fn copy_fields(fields: &[SettingField], ids: &dyn IdSource) -> Vec<SettingField> {
    fields
        .iter()
        .filter(|f| !f.is_deleted())
        .map(|f| SettingField {
            id: ids.new_id(),
            name: f.name.clone(),
            kind: f.kind.clone(),
            deleted_at: None,
        })
        .collect()
}

fn catalog_fields(model: &CatalogModel, ids: &dyn IdSource) -> Vec<SettingField> {
    model
        .setting_fields
        .iter()
        .filter_map(|f| {
            let kind = match f.kind {
                CatalogKind::Number { min, max } => SettingKind::new_number(min, max).ok()?,
                CatalogKind::Letter { min, max } => SettingKind::new_letter(min, max).ok()?,
                CatalogKind::OnOff => SettingKind::OnOff,
                CatalogKind::Choice(o) => {
                    SettingKind::new_choice(o.iter().map(|s| s.to_string()).collect()).ok()?
                }
            };
            Some(SettingField {
                id: ids.new_id(),
                name: f.name.to_string(),
                kind,
                deleted_at: None,
            })
        })
        .collect()
}

fn catalog_weights(model: &CatalogModel) -> WeightList {
    model
        .weights
        .and_then(|w| {
            generate_kg(
                Grams::new(w.start_g),
                Grams::new(w.step_g),
                usize::try_from(w.count).ok()?,
            )
            .ok()
        })
        .unwrap_or_else(|| {
            let kind = model.exercises.first().and_then(|n| match_name(n));
            default_weights(None, Some(model.machine_type), kind.map(|s| s.kind))
        })
}

/// `name`, or `name 2`, `name 3`, ... when a live machine of `gym` has the name already
/// (ignoring case).
pub fn free_name(name: &str, gym: &RecordId, machines: &[Machine]) -> String {
    let taken = |candidate: &str| {
        let candidate = candidate.to_lowercase();
        machines.iter().any(|m| {
            !m.meta.is_deleted() && &m.gym == gym && m.name.trim().to_lowercase() == candidate
        })
    };
    if !taken(name) {
        return name.to_string();
    }
    (2..)
        .map(|n| format!("{name} {n}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| name.to_string())
}

/// The name proposed for a machine of `model`: its main exercise, free in `gym`. Maker and model
/// are shown as the second line.
pub fn proposed_name(model: &CatalogModel, gym: &RecordId, machines: &[Machine]) -> String {
    let main = model.exercises.first().copied().unwrap_or(model.name);
    free_name(main, gym, machines)
}

fn from_catalog_model(
    gym: &RecordId,
    model: &CatalogModel,
    identifiers: Vec<Identifier>,
    machines: &[Machine],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Machine {
    Machine {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        gym: gym.clone(),
        name: proposed_name(model, gym, machines),
        maker: Some(model.maker.to_string()),
        model: Some(model.name.to_string()),
        machine_type: model.machine_type,
        exercises: Vec::new(),
        identifiers,
        weights: catalog_weights(model),
        setting_fields: catalog_fields(model, ids),
        per_exercise_only: model.per_exercise_only,
        aliases: Vec::new(),
    }
}

/// A copy of `src` for another gym: new id, the given gym, the same name, exercises, weights and
/// settings fields (new field ids), no identifiers. The caller saves the result.
pub fn copy_to_gym(
    src: &Machine,
    gym: &RecordId,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Machine {
    Machine {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        gym: gym.clone(),
        name: src.name.clone(),
        maker: src.maker.clone(),
        model: src.model.clone(),
        machine_type: src.machine_type,
        exercises: src.exercises.clone(),
        identifiers: Vec::new(),
        weights: src.weights.clone(),
        setting_fields: copy_fields(&src.setting_fields, ids),
        per_exercise_only: src.per_exercise_only,
        aliases: src.aliases.clone(),
    }
}

/// Turns a scan or typed number into an [`Identification`].
///
/// Order: a live machine of the active gym with the identifier is `Known`; a QR text of a
/// live machine in another gym gives a copy; a QR text matching the catalog gives a pre-fill;
/// otherwise `LinkOnce`. A typed number only matches number identifiers of the active gym.
pub fn identify(
    input: &Scanned,
    active_gym: &RecordId,
    machines: &[Machine],
    catalog: &Catalog,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Identification {
    let identifier = match input {
        Scanned::Qr(t) => Identifier::QrText(t.clone()),
        Scanned::Number(n) => Identifier::Number(n.clone()),
    }
    .normalized();
    let live = || machines.iter().filter(|m| !m.meta.is_deleted());

    if let Some(m) = live().find(|m| &m.gym == active_gym && m.has_identifier(&identifier)) {
        return Identification::Known(m.meta.id.clone());
    }
    let Identifier::QrText(text) = &identifier else {
        return Identification::LinkOnce;
    };
    if let Some(src) = live().find(|m| &m.gym != active_gym && m.has_identifier(&identifier)) {
        let mut machine = copy_to_gym(src, active_gym, ids, clock);
        machine.identifiers = vec![identifier.clone()];
        return Identification::CopyFromOtherGym(MachineDraft { machine });
    }
    if let Some(model) = catalog.find_by_code(text) {
        let machine = from_catalog_model(active_gym, model, vec![identifier], machines, ids, clock);
        return Identification::FromCatalog(MachineDraft { machine });
    }
    Identification::LinkOnce
}

/// Adds an identifier to a machine. Fails if another live machine in the same gym has it.
/// Linking an identifier the machine already has changes nothing.
pub fn link_identifier(
    machine: &Machine,
    identifier: Identifier,
    others_in_gym: &[Machine],
) -> Result<Machine, LinkError> {
    let identifier = identifier.normalized();
    if let Some(other) = others_in_gym.iter().find(|m| {
        !m.meta.is_deleted()
            && m.gym == machine.gym
            && m.meta.id != machine.meta.id
            && m.has_identifier(&identifier)
    }) {
        return Err(LinkError::AlreadyLinked(other.meta.id.clone()));
    }
    let mut out = machine.clone();
    if !out.has_identifier(&identifier) {
        out.identifiers.push(identifier);
    }
    Ok(out)
}

/// Removes an identifier from a machine. An identifier the machine does not have changes nothing.
pub fn unlink_identifier(machine: &Machine, identifier: &Identifier) -> Machine {
    let identifier = identifier.clone().normalized();
    let mut out = machine.clone();
    out.identifiers
        .retain(|i| i.clone().normalized() != identifier);
    out
}

/// A new machine from the name plate, named `name`. When `name` is empty it is the main exercise
/// of the catalog model, else `"Maker Model"` (the maker alone when the model is empty, which
/// stores `model: None`). An empty maker stores
/// `maker: None`; the caller then has to give a name. Type, kind and weights come from
/// the catalog model when it exists, else from `default_weights`.
pub fn new_from_name_plate(
    gym: &RecordId,
    maker: &str,
    model: &str,
    name: &str,
    catalog: &Catalog,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Machine {
    let (maker, model, name) = (maker.trim(), model.trim(), name.trim());
    let found = catalog
        .models_of(maker)
        .into_iter()
        .find(|m| m.name.eq_ignore_ascii_case(model));
    let (machine_type, weights, setting_fields, per_exercise_only) = match found {
        Some(m) => (
            m.machine_type,
            catalog_weights(m),
            catalog_fields(m, ids),
            m.per_exercise_only,
        ),
        None => (
            MachineType::Other,
            default_weights(None, Some(MachineType::Other), Some(ExerciseKind::Machine)),
            Vec::new(),
            false,
        ),
    };
    Machine {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        gym: gym.clone(),
        name: if !name.is_empty() {
            name.to_string()
        } else if let Some(main) = found.and_then(|m| m.exercises.first()) {
            (*main).to_string()
        } else {
            format!("{maker} {model}").trim().to_string()
        },
        maker: (!maker.is_empty()).then(|| maker.to_string()),
        model: (!model.is_empty()).then(|| model.to_string()),
        machine_type,
        exercises: Vec::new(),
        identifiers: Vec::new(),
        weights,
        setting_fields,
        per_exercise_only,
        aliases: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CatalogField, CatalogWeights, QrPattern, QrRule};
    use crate::record::Timestamp;
    use crate::testing::{FixedClock, SeqIdSource};

    const GYM_A: &str = "gym-a";
    const GYM_B: &str = "gym-b";

    fn weights() -> WeightList {
        generate_kg(Grams::new(10_000), Grams::new(10_000), 5).unwrap()
    }

    fn machine(id: &str, gym: &str, identifiers: Vec<Identifier>) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: "Chest Press".into(),
            maker: Some("Technogym".into()),
            model: Some("Selection 700".into()),
            machine_type: MachineType::Selectorized,
            exercises: vec![RecordId::new("ex-1")],
            identifiers,
            weights: weights(),
            setting_fields: vec![SettingField {
                id: RecordId::new("f-1"),
                name: "Seat".into(),
                kind: SettingKind::new_number(1, 12).unwrap(),
                deleted_at: None,
            }],
            per_exercise_only: true,
            aliases: vec![],
        }
    }

    fn qr(t: &str) -> Identifier {
        Identifier::QrText(t.into())
    }

    fn num(t: &str) -> Identifier {
        Identifier::Number(t.into())
    }

    fn run(input: Scanned, machines: &[Machine], catalog: &Catalog) -> Identification {
        identify(
            &input,
            &RecordId::new(GYM_A),
            machines,
            catalog,
            &SeqIdSource::new(),
            &FixedClock::new(Timestamp(100)),
        )
    }

    static FIELDS: [CatalogField; 2] = [
        CatalogField {
            name: "Seat",
            kind: CatalogKind::Number { min: 1, max: 10 },
        },
        CatalogField {
            name: "Grip",
            kind: CatalogKind::Letter { min: 'A', max: 'C' },
        },
    ];

    fn catalog() -> Catalog {
        Catalog::from_tables(
            vec!["Test"],
            vec![CatalogModel {
                maker: "Test",
                line: "Line",
                name: "Press",
                machine_type: MachineType::PlateLoaded,
                exercises: &["Chest press"],
                weights: Some(CatalogWeights {
                    start_g: 7_000,
                    step_g: 3_000,
                    count: 4,
                }),
                setting_fields: &FIELDS,
                per_exercise_only: true,
            }],
            vec![QrPattern {
                maker: "Test",
                model: "Press",
                rule: QrRule::Prefix("TST-"),
            }],
        )
    }

    #[test]
    fn qr_known_in_active_gym() {
        let ms = [machine("m1", GYM_A, vec![qr("X1")])];
        let r = run(Scanned::Qr(" X1 ".into()), &ms, Catalog::builtin());
        assert_eq!(r, Identification::Known(RecordId::new("m1")));
    }

    #[test]
    fn number_known_trimmed_and_case_insensitive() {
        let ms = [
            machine("m1", GYM_A, vec![num("12")]),
            machine("m2", GYM_A, vec![num("a7")]),
        ];
        let c = Catalog::builtin();
        assert_eq!(
            run(Scanned::Number(" 12".into()), &ms, c),
            Identification::Known(RecordId::new("m1"))
        );
        assert_eq!(
            run(Scanned::Number("A7".into()), &ms, c),
            Identification::Known(RecordId::new("m2"))
        );
    }

    #[test]
    fn qr_and_number_do_not_cross() {
        let ms = [machine("m1", GYM_A, vec![qr("12"), num("X1")])];
        let c = Catalog::builtin();
        assert_eq!(
            run(Scanned::Number("12".into()), &ms, c),
            Identification::LinkOnce
        );
        assert_eq!(
            run(Scanned::Qr("X1".into()), &ms, c),
            Identification::LinkOnce
        );
    }

    #[test]
    fn copy_to_gym_copies_everything_but_ids_and_identifiers() {
        let src = machine("m1", GYM_A, vec![qr("QR-1"), num("7")]);
        let ids = SeqIdSource::new();
        let copy = copy_to_gym(
            &src,
            &RecordId::new(GYM_B),
            &ids,
            &FixedClock::new(Timestamp(100)),
        );
        assert_ne!(copy.meta.id, src.meta.id);
        assert_eq!(copy.gym, RecordId::new(GYM_B));
        assert!(copy.identifiers.is_empty());
        assert_eq!(copy.exercises, src.exercises);
        assert_eq!(copy.weights, src.weights);
        assert_eq!(copy.name, src.name);
        assert_eq!(copy.setting_fields.len(), 1);
        assert_ne!(copy.setting_fields[0].id, src.setting_fields[0].id);
        assert_eq!(copy.setting_fields[0].name, "Seat");
    }

    #[test]
    fn qr_copies_from_other_gym() {
        let ms = [machine("m1", GYM_B, vec![qr("X1"), num("5")])];
        let r = run(Scanned::Qr("X1".into()), &ms, Catalog::builtin());
        let Identification::CopyFromOtherGym(d) = r else {
            panic!("expected copy, got {r:?}");
        };
        let m = d.machine;
        assert_eq!(m.gym, RecordId::new(GYM_A));
        assert_eq!(m.maker.as_deref(), Some("Technogym"));
        assert_eq!(m.model.as_deref(), Some("Selection 700"));
        assert_eq!(m.weights, weights());
        assert_eq!(m.identifiers, vec![qr("X1")]);
        assert_eq!(m.exercises, vec![RecordId::new("ex-1")]);
        assert_eq!(m.setting_fields.len(), 1);
        assert_eq!(m.setting_fields[0].name, "Seat");
        assert_ne!(m.setting_fields[0].id, RecordId::new("f-1"));
        assert_ne!(m.meta.id, RecordId::new("m1"));
        assert_eq!(m.meta.updated_at, Timestamp(100));
    }

    #[test]
    fn number_is_not_matched_across_gyms() {
        let ms = [machine("m1", GYM_B, vec![num("12")])];
        let r = run(Scanned::Number("12".into()), &ms, Catalog::builtin());
        assert_eq!(r, Identification::LinkOnce);
    }

    #[test]
    fn qr_from_catalog() {
        let r = run(Scanned::Qr("TST-001".into()), &[], &catalog());
        let Identification::FromCatalog(d) = r else {
            panic!("expected catalog, got {r:?}");
        };
        let m = d.machine;
        assert_eq!(m.gym, RecordId::new(GYM_A));
        assert_eq!(m.name, "Chest press");
        assert_eq!(m.machine_type, MachineType::PlateLoaded);
        assert_eq!(
            m.weights
                .values()
                .iter()
                .map(|g| g.get())
                .collect::<Vec<_>>(),
            [7_000, 10_000, 13_000, 16_000]
        );
        assert_eq!(m.setting_fields.len(), 2);
        assert_eq!(
            m.setting_fields[1].kind,
            SettingKind::Letter { min: 'A', max: 'C' }
        );
        assert_ne!(m.setting_fields[0].id, m.setting_fields[1].id);
        assert!(m.per_exercise_only);
        assert_eq!(m.identifiers, vec![qr("TST-001")]);
    }

    #[test]
    fn unknown_text_is_link_once() {
        let r = run(Scanned::Qr("nope".into()), &[], &catalog());
        assert_eq!(r, Identification::LinkOnce);
    }

    #[test]
    fn deleted_machine_is_ignored() {
        let mut a = machine("m1", GYM_A, vec![qr("X1")]);
        a.meta.soft_delete(Timestamp(5));
        let mut b = machine("m2", GYM_B, vec![qr("X1")]);
        b.meta.soft_delete(Timestamp(5));
        let r = run(Scanned::Qr("X1".into()), &[a, b], Catalog::builtin());
        assert_eq!(r, Identification::LinkOnce);
    }

    #[test]
    fn link_rejects_identifier_of_other_live_machine() {
        let target = machine("m1", GYM_A, vec![]);
        let other = machine("m2", GYM_A, vec![num("12")]);
        let err = link_identifier(&target, num(" 12 "), std::slice::from_ref(&other));
        assert_eq!(err, Err(LinkError::AlreadyLinked(RecordId::new("m2"))));
    }

    #[test]
    fn link_adds_identifier_and_ignores_deleted_or_other_gym() {
        let target = machine("m1", GYM_A, vec![]);
        let mut deleted = machine("m2", GYM_A, vec![qr("X1")]);
        deleted.meta.soft_delete(Timestamp(5));
        let elsewhere = machine("m3", GYM_B, vec![qr("X1")]);
        let linked = link_identifier(&target, qr(" X1 "), &[deleted, elsewhere]).unwrap();
        assert_eq!(linked.identifiers, vec![qr("X1")]);
        let again = link_identifier(&linked, qr("X1"), &[]).unwrap();
        assert_eq!(again.identifiers.len(), 1);
    }

    #[test]
    fn unlink_removes_only_the_given_identifier() {
        let m = machine("m1", GYM_A, vec![qr("X1"), num("7")]);
        let out = unlink_identifier(&m, &qr(" X1 "));
        assert_eq!(out.identifiers, vec![num("7")]);
    }

    #[test]
    fn unlink_of_an_unknown_identifier_changes_nothing() {
        let m = machine("m1", GYM_A, vec![qr("X1")]);
        assert_eq!(unlink_identifier(&m, &qr("nope")), m);
    }

    #[test]
    fn a_model_proposes_its_main_exercise_as_a_free_name() {
        let c = Catalog::builtin();
        let dual = c.search_models("Technogym", "700 dual abductor")[0];
        assert_eq!(dual.exercises, ["Hip abduction", "Hip adduction"]);
        let gym = RecordId::new(GYM_A);
        assert_eq!(proposed_name(dual, &gym, &[]), "Hip abduction");
        let mut taken = machine("m1", GYM_A, vec![]);
        taken.name = "hip Abduction".into();
        assert_eq!(proposed_name(dual, &gym, &[taken]), "Hip abduction 2");
    }

    #[test]
    fn a_machine_saved_before_the_models_loads_unchanged() {
        let json = r#"{"id":"m1","updated_at":1,"gym":"g","name":"Technogym Selection 700",
            "maker":"Technogym","model":"Selection 700","machine_type":"other",
            "exercises":["e1"],"identifiers":[],"weights":[5000,10000]}"#;
        let m: Machine = serde_json::from_str(json).unwrap();
        assert_eq!(m.name, "Technogym Selection 700");
        assert_eq!(m.exercises, vec![RecordId::new("e1")]);
        assert_eq!(m.machine_type, MachineType::Other);
    }

    #[test]
    fn name_plate_unknown_model_uses_defaults() {
        let m = new_from_name_plate(
            &RecordId::new(GYM_A),
            "Technogym",
            "Selection 700",
            "",
            Catalog::builtin(),
            &SeqIdSource::new(),
            &FixedClock::new(Timestamp(7)),
        );
        assert_eq!(m.name, "Technogym Selection 700");
        assert_eq!(
            m.weights,
            default_weights(None, Some(MachineType::Other), None)
        );
        assert_eq!(m.weights.values().len(), 30);
        assert!(m.identifiers.is_empty());
    }

    #[test]
    fn name_plate_empty_model_is_none_and_name_is_maker() {
        let m = new_from_name_plate(
            &RecordId::new(GYM_A),
            "Technogym",
            "  ",
            "",
            Catalog::builtin(),
            &SeqIdSource::new(),
            &FixedClock::new(Timestamp(7)),
        );
        assert_eq!(m.name, "Technogym");
        assert_eq!(m.maker.as_deref(), Some("Technogym"));
        assert_eq!(m.model, None);
        assert_eq!(m.machine_type, MachineType::Other);
        assert_eq!(
            m.weights,
            default_weights(None, Some(MachineType::Other), None)
        );
    }

    #[test]
    fn name_plate_without_a_maker_takes_the_name() {
        let m = new_from_name_plate(
            &RecordId::new(GYM_A),
            " ",
            "",
            " Press by the door ",
            Catalog::builtin(),
            &SeqIdSource::new(),
            &FixedClock::new(Timestamp(7)),
        );
        assert_eq!(m.name, "Press by the door");
        assert_eq!((m.maker, m.model), (None, None));
    }

    #[test]
    fn name_plate_known_model_uses_catalog() {
        let m = new_from_name_plate(
            &RecordId::new(GYM_A),
            "Test",
            "press",
            "",
            &catalog(),
            &SeqIdSource::new(),
            &FixedClock::new(Timestamp(7)),
        );
        assert_eq!(m.machine_type, MachineType::PlateLoaded);
        assert_eq!(m.weights.values().len(), 4);
        assert_eq!(m.setting_fields.len(), 2);
    }

    #[test]
    fn record_roundtrip() {
        let m = machine("m1", GYM_A, vec![qr("X1"), num("3")]);
        let json = serde_json::to_string(&m).unwrap();
        assert_eq!(serde_json::from_str::<Machine>(&json).unwrap(), m);
    }
}
