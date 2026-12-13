//! Reading the answer of an address search (task #91).
//!
//! The browser asks the public OpenStreetMap search service Nominatim; `pumpen-web` does the
//! request, this module only reads the JSON text of the answer. It is pure Rust and needs no
//! browser API, so it is tested natively with `cargo test`.

use std::fmt;

use serde::Deserialize;

use crate::gym::GeoPoint;

/// The service allows one request per second at most.
pub const MIN_REQUEST_GAP_MS: u64 = 1_000;

/// Why an address search gave no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GeocodeError {
    /// No connection, or the service could not be reached.
    Offline,
    /// No answer within the time limit.
    Timeout,
    /// The service answered with this HTTP status.
    Http(u16),
    /// The answer is not what the service sends, or holds an impossible position.
    BadResponse,
}

impl fmt::Display for GeocodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Offline => write!(f, "no connection"),
            Self::Timeout => write!(f, "no answer in time"),
            Self::Http(status) => write!(f, "the service answered with error {status}"),
            Self::BadResponse => write!(f, "the answer could not be read"),
        }
    }
}

impl std::error::Error for GeocodeError {}

#[derive(Deserialize)]
struct Hit {
    lat: String,
    lon: String,
}

/// Reads the first hit of a `format=jsonv2` search answer. `lat` and `lon` are strings there.
/// An empty list gives `Ok(None)`; malformed JSON, a hit without both numbers and values outside
/// -90..=90 / -180..=180 give an error.
pub fn parse_search_response(json: &str) -> Result<Option<GeoPoint>, GeocodeError> {
    let hits: Vec<Hit> = serde_json::from_str(json).map_err(|_| GeocodeError::BadResponse)?;
    let Some(hit) = hits.first() else {
        return Ok(None);
    };
    let number = |text: &str| {
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .ok_or(GeocodeError::BadResponse)
    };
    let lat = number(&hit.lat)?;
    let lon = number(&hit.lon)?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(GeocodeError::BadResponse);
    }
    Ok(Some(GeoPoint { lat, lon }))
}

/// Whether a request may start now, given the time of the last one (both in milliseconds).
/// A clock that went backwards counts as too early.
pub fn may_request(last_ms: Option<u64>, now_ms: u64) -> bool {
    match last_ms {
        None => true,
        Some(last) => now_ms >= last && now_ms - last >= MIN_REQUEST_GAP_MS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BERLIN: &str = r#"[{"place_id":145549253,"licence":"Data © OpenStreetMap contributors, ODbL 1.0. http://osm.org/copyright","osm_type":"relation","osm_id":62422,"lat":"52.5173885","lon":"13.3951309","category":"boundary","type":"administrative","place_rank":8,"importance":0.85,"addresstype":"city","name":"Berlin","display_name":"Berlin, Deutschland","boundingbox":["52.33","52.67","13.08","13.76"]}]"#;

    #[test]
    fn reads_the_first_hit() {
        let p = parse_search_response(BERLIN).unwrap().unwrap();
        assert_eq!(p.lat, 52.5173885);
        assert_eq!(p.lon, 13.3951309);
    }

    #[test]
    fn only_the_first_of_many_hits_counts() {
        let json = r#"[{"lat":"1.5","lon":"-2.5"},{"lat":"10","lon":"20"}]"#;
        let p = parse_search_response(json).unwrap().unwrap();
        assert_eq!((p.lat, p.lon), (1.5, -2.5));
    }

    #[test]
    fn empty_list_is_no_hit() {
        assert_eq!(parse_search_response("[]"), Ok(None));
        assert_eq!(parse_search_response(" [ ] "), Ok(None));
    }

    #[test]
    fn malformed_input_is_an_error() {
        for bad in [
            "",
            "not json",
            "{}",
            r#"{"lat":"1","lon":"2"}"#,
            "[{",
            r#"[{"lat":"1"}]"#,
            r#"[{"lat":1.0,"lon":2.0}]"#,
            r#"[{"lat":"abc","lon":"2"}]"#,
            r#"[{"lat":"","lon":"2"}]"#,
            r#"[{"lat":"NaN","lon":"2"}]"#,
            r#"[{"lat":"inf","lon":"2"}]"#,
        ] {
            assert_eq!(
                parse_search_response(bad),
                Err(GeocodeError::BadResponse),
                "{bad}"
            );
        }
    }

    #[test]
    fn out_of_range_is_an_error() {
        for bad in [
            r#"[{"lat":"90.0001","lon":"0"}]"#,
            r#"[{"lat":"-91","lon":"0"}]"#,
            r#"[{"lat":"0","lon":"180.5"}]"#,
            r#"[{"lat":"0","lon":"-181"}]"#,
        ] {
            assert_eq!(
                parse_search_response(bad),
                Err(GeocodeError::BadResponse),
                "{bad}"
            );
        }
    }

    #[test]
    fn the_limits_themselves_are_fine() {
        let p = parse_search_response(r#"[{"lat":"-90","lon":"180"}]"#)
            .unwrap()
            .unwrap();
        assert_eq!((p.lat, p.lon), (-90.0, 180.0));
    }

    #[test]
    fn two_taps_within_a_second_send_one_request() {
        assert!(may_request(None, 0));
        assert!(!may_request(Some(5_000), 5_000));
        assert!(!may_request(Some(5_000), 5_999));
        assert!(may_request(Some(5_000), 6_000));
        assert!(!may_request(Some(5_000), 4_000), "clock went backwards");
    }
}
