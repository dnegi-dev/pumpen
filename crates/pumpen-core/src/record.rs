//! Record identity and change time. Owned by task #19.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

const MS_PER_DAY: i64 = 86_400_000;

/// Identifier of a record: UUID text.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RecordId(pub String);

impl RecordId {
    /// Wraps id text.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A point in time: UTC milliseconds since the Unix epoch.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Timestamp(pub i64);

impl Timestamp {
    /// UTC calendar date as (year, month 1-12, day 1-31).
    pub fn to_utc_ymd(self) -> (i32, u32, u32) {
        civil_from_days(self.0.div_euclid(MS_PER_DAY))
    }

    /// RFC 3339 text in UTC with milliseconds, e.g. `2024-02-29T12:34:56.789Z`.
    pub fn to_rfc3339(self) -> String {
        let (y, m, d) = self.to_utc_ymd();
        let ms_of_day = self.0.rem_euclid(MS_PER_DAY);
        let (h, min, s, ms) = (
            ms_of_day / 3_600_000,
            ms_of_day / 60_000 % 60,
            ms_of_day / 1000 % 60,
            ms_of_day % 1000,
        );
        format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}.{ms:03}Z")
    }

    /// Whole UTC days between `other` and `self` (negative if `self` is earlier).
    pub fn days_since(self, other: Timestamp) -> i64 {
        self.0.div_euclid(MS_PER_DAY) - other.0.div_euclid(MS_PER_DAY)
    }
}

/// Days since 1970-01-01 to civil date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y as i32, m, d)
}

/// Identity and change time shared by every record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordMeta {
    pub id: RecordId,
    pub updated_at: Timestamp,
    #[serde(default)]
    pub deleted_at: Option<Timestamp>,
}

impl RecordMeta {
    /// Fresh live metadata.
    pub fn new(id: RecordId, now: Timestamp) -> Self {
        Self {
            id,
            updated_at: now,
            deleted_at: None,
        }
    }

    /// Marks the record as changed at `now`.
    pub fn touch(&mut self, now: Timestamp) {
        self.updated_at = now;
    }

    /// Soft-deletes the record: sets both `deleted_at` and `updated_at`.
    pub fn soft_delete(&mut self, now: Timestamp) {
        self.deleted_at = Some(now);
        self.updated_at = now;
    }

    /// Whether the record is soft-deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}

/// A stored record. Embed `meta` with `#[serde(flatten)]`.
pub trait Record: Serialize + DeserializeOwned + Clone {
    /// Store name, one of [`stores`].
    const STORE: &'static str;
    fn meta(&self) -> &RecordMeta;
    fn meta_mut(&mut self) -> &mut RecordMeta;
}

/// Store-name constants.
pub mod stores {
    pub const PEOPLE: &str = "people";
    pub const GYMS: &str = "gyms";
    pub const EXERCISES: &str = "exercises";
    pub const MACHINES: &str = "machines";
    pub const MACHINE_SETTINGS: &str = "machine_settings";
    pub const PLANS: &str = "plans";
    pub const WORKOUTS: &str = "workouts";
    pub const SETS: &str = "sets";
    pub const SKIPS: &str = "skips";
    pub const APP_SETTINGS: &str = "app_settings";
    pub const WORKOUT_TYPES: &str = "workout_types";
    pub const MUSCLE_GROUPS: &str = "muscle_groups";
    pub const ALL: &[&str] = &[
        PEOPLE,
        GYMS,
        EXERCISES,
        MACHINES,
        MACHINE_SETTINGS,
        PLANS,
        WORKOUTS,
        SETS,
        SKIPS,
        APP_SETTINGS,
        WORKOUT_TYPES,
        MUSCLE_GROUPS,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct Thing {
        #[serde(flatten)]
        meta: RecordMeta,
        name: String,
    }

    impl Record for Thing {
        const STORE: &'static str = stores::PEOPLE;
        fn meta(&self) -> &RecordMeta {
            &self.meta
        }
        fn meta_mut(&mut self) -> &mut RecordMeta {
            &mut self.meta
        }
    }

    #[test]
    fn touch_and_soft_delete() {
        let mut m = RecordMeta::new(RecordId::new("a"), Timestamp(1));
        assert!(!m.is_deleted());
        m.touch(Timestamp(5));
        assert_eq!(m.updated_at, Timestamp(5));
        assert_eq!(m.deleted_at, None);
        m.soft_delete(Timestamp(9));
        assert!(m.is_deleted());
        assert_eq!(m.deleted_at, Some(Timestamp(9)));
        assert_eq!(m.updated_at, Timestamp(9));
    }

    #[test]
    fn flatten_roundtrip() {
        let mut t = Thing {
            meta: RecordMeta::new(RecordId::new("x"), Timestamp(10)),
            name: "n".into(),
        };
        t.meta_mut().soft_delete(Timestamp(20));
        let v = serde_json::to_value(&t).unwrap();
        assert_eq!(v["id"], "x");
        assert_eq!(v["updated_at"], 20);
        assert_eq!(v["deleted_at"], 20);
        assert_eq!(v["name"], "n");
        assert!(v.get("meta").is_none());
        let back: Thing = serde_json::from_value(v).unwrap();
        assert_eq!(back, t);
        assert_eq!(back.meta().id.as_str(), "x");
    }

    #[test]
    fn dates() {
        assert_eq!(Timestamp(0).to_utc_ymd(), (1970, 1, 1));
        assert_eq!(Timestamp(0).to_rfc3339(), "1970-01-01T00:00:00.000Z");
        // 2024-02-29T12:34:56.789Z
        let leap = Timestamp(1_709_210_096_789);
        assert_eq!(leap.to_utc_ymd(), (2024, 2, 29));
        assert_eq!(leap.to_rfc3339(), "2024-02-29T12:34:56.789Z");
        // 2023-12-31T23:59:59.999Z and one ms later
        let end = Timestamp(1_704_067_199_999);
        assert_eq!(end.to_rfc3339(), "2023-12-31T23:59:59.999Z");
        assert_eq!(Timestamp(end.0 + 1).to_utc_ymd(), (2024, 1, 1));
        // before the epoch
        assert_eq!(Timestamp(-1).to_rfc3339(), "1969-12-31T23:59:59.999Z");
        // 2100 is not a leap year
        assert_eq!(Timestamp(4_107_542_400_000).to_utc_ymd(), (2100, 3, 1));
    }

    #[test]
    fn days_since_counts_utc_days() {
        let a = Timestamp(1_704_067_199_999);
        let b = Timestamp(a.0 + 1);
        assert_eq!(b.days_since(a), 1);
        assert_eq!(a.days_since(b), -1);
        assert_eq!(a.days_since(a), 0);
    }

    #[test]
    fn store_names_are_unique() {
        let mut v = stores::ALL.to_vec();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), 12);
    }
}
