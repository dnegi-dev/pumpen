//! Sets CSV. Owned by task #28.
//!
//! For viewing only: restore never reads it ([ADR 0004](../../../docs/adr/0004-json-backup-and-sets-csv-export.md)).
//! The caller builds the rows, so this module knows no record type. Soft-deleted records are
//! left out by the caller. Quoting follows RFC 4180; every line, the header included, ends with CRLF.

/// The sets CSV header, in column order.
pub const SETS_CSV_HEADER: &str = "date,workout,person,exercise,machine,set,reps,weight_kg,level";

/// One row of the sets CSV: one set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetCsvRow {
    pub date: String,
    pub workout: String,
    pub person: String,
    pub exercise: String,
    pub machine: String,
    pub set_number: u32,
    pub reps: u32,
    /// Already formatted by `format_kg_exact` (weights task); empty cell when `None`.
    pub weight_kg: Option<String>,
    /// Empty cell when `None`.
    pub level: Option<u32>,
}

/// The whole CSV text: header and one line per row, each ending with CRLF.
pub fn write_sets_csv(rows: &[SetCsvRow]) -> String {
    let mut out = String::new();
    out.push_str(SETS_CSV_HEADER);
    out.push_str("\r\n");
    for row in rows {
        let fields = [
            quote_field(&row.date),
            quote_field(&row.workout),
            quote_field(&row.person),
            quote_field(&row.exercise),
            quote_field(&row.machine),
            row.set_number.to_string(),
            row.reps.to_string(),
            quote_field(row.weight_kg.as_deref().unwrap_or("")),
            row.level.map(|l| l.to_string()).unwrap_or_default(),
        ];
        out.push_str(&fields.join(","));
        out.push_str("\r\n");
    }
    out
}

/// Quotes a field when it holds a comma, a quote, CR or LF; doubles its quotes (RFC 4180).
fn quote_field(text: &str) -> String {
    if text.contains([',', '"', '\r', '\n']) {
        let mut quoted = String::with_capacity(text.len() + 2);
        quoted.push('"');
        for c in text.chars() {
            if c == '"' {
                quoted.push('"');
            }
            quoted.push(c);
        }
        quoted.push('"');
        quoted
    } else {
        text.to_owned()
    }
}

/// File name for the sets CSV exported at `now`, from its UTC date.
pub fn sets_csv_file_name(now: crate::record::Timestamp) -> String {
    let (y, m, d) = now.to_utc_ymd();
    format!("pumpen-sets-{y:04}-{m:02}-{d:02}.csv")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Timestamp;

    fn row() -> SetCsvRow {
        SetCsvRow {
            date: "2026-12-12".into(),
            workout: "Mon group".into(),
            person: "Ana".into(),
            exercise: "Lat pulldown".into(),
            machine: "12".into(),
            set_number: 1,
            reps: 10,
            weight_kg: Some("61.25".into()),
            level: None,
        }
    }

    #[test]
    fn header_only_when_there_are_no_rows() {
        assert_eq!(
            write_sets_csv(&[]),
            "date,workout,person,exercise,machine,set,reps,weight_kg,level\r\n"
        );
    }

    #[test]
    fn comma_and_quote_are_quoted_and_quotes_doubled() {
        let mut r = row();
        r.exercise = "Lat pulldown, wide grip".into();
        r.machine = "Cable \"Pro\" 2".into();
        let text = write_sets_csv(&[r]);
        let line = text.lines().nth(1).unwrap();
        assert_eq!(
            line,
            "2026-12-12,Mon group,Ana,\"Lat pulldown, wide grip\",\"Cable \"\"Pro\"\" 2\",1,10,61.25,"
        );
    }

    #[test]
    fn carriage_return_and_newline_inside_a_field_are_quoted() {
        let mut r = row();
        r.workout = "Line one\r\nLine two".into();
        let text = write_sets_csv(&[r]);
        assert!(text.contains("\"Line one\r\nLine two\""));
    }

    #[test]
    fn lines_end_with_crlf_and_no_bare_lf() {
        let text = write_sets_csv(&[row(), row()]);
        assert!(text.ends_with("\r\n"));
        assert_eq!(text.matches("\r\n").count(), 3);
        let bare_lf = text
            .as_bytes()
            .iter()
            .enumerate()
            .filter(|&(i, &b)| b == b'\n' && (i == 0 || text.as_bytes()[i - 1] != b'\r'))
            .count();
        assert_eq!(bare_lf, 0);
    }

    #[test]
    fn weight_and_level_go_in_their_own_columns() {
        let mut with_weight = row();
        with_weight.weight_kg = Some("61.25".into());
        with_weight.level = None;
        let mut with_level = row();
        with_level.weight_kg = None;
        with_level.level = Some(4);

        let text = write_sets_csv(&[with_weight, with_level]);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[1].ends_with(",1,10,61.25,"));
        assert!(lines[2].ends_with(",1,10,,4"));
    }

    #[test]
    fn plain_fields_are_not_quoted() {
        let text = write_sets_csv(&[row()]);
        assert_eq!(
            text.lines().nth(1).unwrap(),
            "2026-12-12,Mon group,Ana,Lat pulldown,12,1,10,61.25,"
        );
    }

    #[test]
    fn sets_csv_file_name_uses_utc_date() {
        assert_eq!(
            sets_csv_file_name(Timestamp(1_797_033_600_000)),
            "pumpen-sets-2026-12-12.csv"
        );
    }
}
