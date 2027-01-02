use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde_json::Value;

/// A frontmatter timestamp in either form the Open Knowledge Format allows:
/// an RFC 3339 datetime with an explicit offset, or a date alone, which is
/// the start of that day in UTC. `None` for any other value.
pub fn frontmatter_timestamp(value: Option<&Value>) -> Option<DateTime<Utc>> {
    let text = value?.as_str()?.trim();
    if let Ok(at) = DateTime::parse_from_rfc3339(text) {
        return Some(at.with_timezone(&Utc));
    }
    // chrono's `%m` and `%d` also take one digit, which RFC 3339 does not.
    if text.len() != "YYYY-MM-DD".len() {
        return None;
    }
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    Some(date.and_time(NaiveTime::MIN).and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::json;

    #[rstest]
    #[case::utc(json!("2026-10-17T00:00:00Z"), "2026-10-17T00:00:00+00:00")]
    #[case::offset(json!(" 2026-10-17T09:00:00+09:00 "), "2026-10-17T00:00:00+00:00")]
    #[case::date_only(json!("2026-10-17"), "2026-10-17T00:00:00+00:00")]
    fn it_reads_both_forms_in_utc(#[case] value: Value, #[case] expected: &str) {
        assert_eq!(
            frontmatter_timestamp(Some(&value)).unwrap().to_rfc3339(),
            expected
        );
    }

    #[rstest]
    #[case::no_offset(json!("2026-10-17T00:00:00"))]
    #[case::no_such_day(json!("2026-02-30"))]
    #[case::one_digit_month(json!("2026-1-17"))]
    #[case::ten_characters_of_another_shape(json!("2026-1-017"))]
    #[case::number(json!(20261017))]
    #[case::blank(json!(""))]
    #[case::null(json!(null))]
    fn it_reads_no_other_form(#[case] value: Value) {
        assert_eq!(frontmatter_timestamp(Some(&value)), None);
    }

    #[test]
    fn it_has_none_without_a_value() {
        assert_eq!(frontmatter_timestamp(None), None);
    }
}
