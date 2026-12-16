//! Gyms. Owned by task #25.

use serde::{Deserialize, Serialize};

use crate::machine::Machine;
use crate::person::Named;
use crate::record::{Record, RecordId, RecordMeta, Timestamp, stores};

/// Radius for choosing a gym by position, in meters (ADR 0007).
pub const GYM_RADIUS_M: f64 = 150.0;

const EARTH_RADIUS_M: f64 = 6_371_000.0;

/// A position on the earth in degrees. Floats are used here only because positions are not weights.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lat: f64,
    pub lon: f64,
}

/// Great-circle distance between two points in meters (haversine formula).
pub fn distance_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let lat1 = a.lat.to_radians();
    let lat2 = b.lat.to_radians();
    let dlat = (b.lat - a.lat).to_radians();
    let dlon = (b.lon - a.lon).to_radians();
    let h = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// A place where workouts happen. The position is optional.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gym {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
    #[serde(default)]
    pub position: Option<GeoPoint>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

impl Record for Gym {
    const STORE: &'static str = stores::GYMS;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

impl Named for Gym {
    fn name(&self) -> &str {
        &self.name
    }
}

/// The gym chosen for a position, with its distance in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GymChoice<'a> {
    pub gym: &'a Gym,
    pub distance_m: f64,
}

/// The nearest live gym with a position within [`GYM_RADIUS_M`] of `position`, or `None`.
/// Gyms that are soft-deleted or have no position are ignored.
pub fn choose_gym<'a>(position: GeoPoint, gyms: &'a [Gym]) -> Option<GymChoice<'a>> {
    gyms.iter()
        .filter(|g| !g.meta.is_deleted())
        .filter_map(|gym| {
            let p = gym.position?;
            Some(GymChoice {
                gym,
                distance_m: distance_m(position, p),
            })
        })
        .filter(|c| c.distance_m <= GYM_RADIUS_M)
        .min_by(|a, b| a.distance_m.total_cmp(&b.distance_m))
}

/// Live gyms for the picking list: the last used gym first, the rest alphabetically by name.
pub fn order_for_picking<'a>(gyms: &'a [Gym], last_used: Option<&RecordId>) -> Vec<&'a Gym> {
    let mut live: Vec<&Gym> = gyms.iter().filter(|g| !g.meta.is_deleted()).collect();
    live.sort_by_key(|g| g.name.to_lowercase());
    let (last, rest): (Vec<&Gym>, Vec<&Gym>) = live
        .into_iter()
        .partition(|g| Some(&g.meta.id) == last_used);
    last.into_iter().chain(rest).collect()
}

/// Saves a confirmed position on the gym and marks it changed at `now`.
pub fn confirm_position(gym: &mut Gym, position: GeoPoint, now: Timestamp) {
    gym.position = Some(position);
    gym.meta.touch(now);
}

/// Why a gym cannot be removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveError {
    /// It is the only live gym; the app always keeps one.
    LastGym,
    /// The gym is already removed.
    AlreadyRemoved,
}

impl std::fmt::Display for RemoveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RemoveError::LastGym => f.write_str("The last gym cannot be removed."),
            RemoveError::AlreadyRemoved => f.write_str("This gym is removed already."),
        }
    }
}

impl std::error::Error for RemoveError {}

/// Whether `gym` may be removed: it is live and another live gym exists in `gyms`.
pub fn can_remove(gym: &Gym, gyms: &[Gym]) -> bool {
    !gym.meta.is_deleted()
        && gyms
            .iter()
            .any(|g| !g.meta.is_deleted() && g.meta.id != gym.meta.id)
}

/// Removes a gym (soft delete) and its live machines. Returns the indices in `machines` that were
/// removed; the caller saves the gym and those machines. Workouts keep their gym id. The last
/// live gym is refused.
pub fn remove(
    gym: &mut Gym,
    gyms: &[Gym],
    machines: &mut [Machine],
    now: Timestamp,
) -> Result<Vec<usize>, RemoveError> {
    if gym.meta.is_deleted() {
        return Err(RemoveError::AlreadyRemoved);
    }
    if !can_remove(gym, gyms) {
        return Err(RemoveError::LastGym);
    }
    gym.meta.soft_delete(now);
    let mut removed = Vec::new();
    for (i, machine) in machines.iter_mut().enumerate() {
        if machine.gym == gym.meta.id && !machine.meta.is_deleted() {
            machine.meta.soft_delete(now);
            removed.push(i);
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: GeoPoint = GeoPoint {
        lat: 52.52,
        lon: 13.405,
    };

    /// The point `meters` due north of `origin`.
    fn north_of(origin: GeoPoint, meters: f64) -> GeoPoint {
        GeoPoint {
            lat: origin.lat + (meters / EARTH_RADIUS_M).to_degrees(),
            lon: origin.lon,
        }
    }

    fn gym(id: &str, name: &str, position: Option<GeoPoint>) -> Gym {
        Gym {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            position,
            aliases: vec![],
        }
    }

    #[test]
    fn distance_matches_known_values() {
        assert!(distance_m(ORIGIN, ORIGIN).abs() < 1e-9);
        let d = distance_m(ORIGIN, north_of(ORIGIN, 1000.0));
        assert!((d - 1000.0).abs() < 0.01, "got {d}");
        // one degree of latitude is about 111.2 km
        let one_degree = distance_m(
            GeoPoint { lat: 0.0, lon: 0.0 },
            GeoPoint { lat: 1.0, lon: 0.0 },
        );
        assert!((one_degree - 111_194.9).abs() < 1.0, "got {one_degree}");
    }

    #[test]
    fn choose_gym_takes_nearest_within_150_m() {
        let gyms = vec![
            gym("b", "B", Some(north_of(ORIGIN, 200.0))),
            gym("a", "A", Some(north_of(ORIGIN, 100.0))),
        ];
        let choice = choose_gym(ORIGIN, &gyms).unwrap();
        assert_eq!(choice.gym.meta.id, RecordId::new("a"));
        assert!((choice.distance_m - 100.0).abs() < 0.01);
    }

    #[test]
    fn choose_gym_limit_is_150_m() {
        let only_b = vec![gym("b", "B", Some(north_of(ORIGIN, 200.0)))];
        assert!(choose_gym(ORIGIN, &only_b).is_none());
        let inside = vec![gym("b", "B", Some(north_of(ORIGIN, 149.0)))];
        assert!(choose_gym(ORIGIN, &inside).is_some());
        let outside = vec![gym("b", "B", Some(north_of(ORIGIN, 151.0)))];
        assert!(choose_gym(ORIGIN, &outside).is_none());
    }

    #[test]
    fn choose_gym_ignores_deleted_and_positionless_gyms() {
        let mut deleted = gym("a", "A", Some(north_of(ORIGIN, 100.0)));
        deleted.meta.soft_delete(Timestamp(2));
        let gyms = vec![
            deleted,
            gym("b", "B", Some(north_of(ORIGIN, 120.0))),
            gym("c", "C", None),
        ];
        assert_eq!(
            choose_gym(ORIGIN, &gyms).unwrap().gym.meta.id,
            RecordId::new("b")
        );
        let no_position = vec![gym("c", "C", None)];
        assert!(choose_gym(ORIGIN, &no_position).is_none());
    }

    #[test]
    fn order_for_picking_puts_last_used_first_then_by_name() {
        let gyms = vec![
            gym("1", "Westside", None),
            gym("2", "alpha club", None),
            gym("3", "Mitte", None),
        ];
        let order: Vec<&str> = order_for_picking(&gyms, Some(&RecordId::new("3")))
            .iter()
            .map(|g| g.name.as_str())
            .collect();
        assert_eq!(order, ["Mitte", "alpha club", "Westside"]);
        let no_last: Vec<&str> = order_for_picking(&gyms, None)
            .iter()
            .map(|g| g.name.as_str())
            .collect();
        assert_eq!(no_last, ["alpha club", "Mitte", "Westside"]);
    }

    #[test]
    fn order_for_picking_skips_deleted_gyms() {
        let mut gone = gym("2", "Alpha", None);
        gone.meta.soft_delete(Timestamp(2));
        let gyms = vec![gone, gym("1", "Beta", None)];
        let order = order_for_picking(&gyms, Some(&RecordId::new("2")));
        assert_eq!(order.len(), 1);
        assert_eq!(order[0].name, "Beta");
    }

    #[test]
    fn confirm_position_saves_and_touches() {
        let mut g = gym("1", "Mitte", None);
        confirm_position(&mut g, ORIGIN, Timestamp(9));
        assert_eq!(g.position, Some(ORIGIN));
        assert_eq!(g.meta.updated_at, Timestamp(9));
    }

    #[test]
    fn gym_serde_round_trip() {
        let mut g = gym("g1", "Mitte", Some(ORIGIN));
        g.aliases = vec!["Downtown".into()];
        g.meta.soft_delete(Timestamp(5));
        let json = serde_json::to_value(&g).unwrap();
        assert_eq!(json["id"], "g1");
        assert_eq!(json["updated_at"], 5);
        assert_eq!(json["deleted_at"], 5);
        let back: Gym = serde_json::from_value(json).unwrap();
        assert_eq!(back, g);
        assert_eq!(Gym::STORE, stores::GYMS);
    }

    fn machine_in(id: &str, gym: &str) -> Machine {
        use crate::kinds::MachineType;
        use crate::units::Grams;
        use crate::weights::generate_kg;
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: id.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: Vec::new(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn remove_soft_deletes_the_gym_and_only_its_live_machines() {
        let gyms = vec![gym("1", "Alpha", None), gym("2", "Beta", None)];
        let mut target = gyms[0].clone();
        let mut gone = machine_in("m3", "1");
        gone.meta.soft_delete(Timestamp(2));
        let mut machines = vec![machine_in("m1", "1"), machine_in("m2", "2"), gone];
        let removed = remove(&mut target, &gyms, &mut machines, Timestamp(9)).unwrap();
        assert_eq!(removed, vec![0]);
        assert_eq!(target.meta.deleted_at, Some(Timestamp(9)));
        assert!(machines[0].meta.is_deleted());
        assert!(!machines[1].meta.is_deleted());
        // The machine that was removed earlier keeps its own removal time.
        assert_eq!(machines[2].meta.deleted_at, Some(Timestamp(2)));
    }

    #[test]
    fn the_last_live_gym_is_refused_and_nothing_changes() {
        let mut other = gym("2", "Beta", None);
        other.meta.soft_delete(Timestamp(2));
        let gyms = vec![gym("1", "Alpha", None), other];
        let mut target = gyms[0].clone();
        let mut machines = vec![machine_in("m1", "1")];
        assert!(!can_remove(&target, &gyms));
        assert_eq!(
            remove(&mut target, &gyms, &mut machines, Timestamp(9)),
            Err(RemoveError::LastGym)
        );
        assert!(!target.meta.is_deleted());
        assert!(!machines[0].meta.is_deleted());
    }

    #[test]
    fn a_removed_gym_cannot_be_removed_again() {
        let gyms = vec![gym("1", "Alpha", None), gym("2", "Beta", None)];
        let mut target = gyms[0].clone();
        target.meta.soft_delete(Timestamp(2));
        assert_eq!(
            remove(&mut target, &gyms, &mut [], Timestamp(9)),
            Err(RemoveError::AlreadyRemoved)
        );
    }
}
