use chrono::{DateTime, Utc};
use serde_json::Value;

use super::generated::frontmatter_generated;
use super::timestamp::frontmatter_timestamp;

const FRONTMATTER_VERIFIED_KEY: &str = "verified";
const HUMAN_ACTOR_PREFIX: &str = "human:";

/// One confirmation of a scrap's content, as the Open Knowledge Format's
/// `verified` records it: who confirmed it, and when. `current` is whether it
/// is about the content as it stands: an entry older than `generated.at`
/// confirmed a text that has changed since, and is kept as history.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct Verification {
    pub by: String,
    pub at: DateTime<Utc>,
    pub current: bool,
}

/// How far a scrap's content has been confirmed, derived from its
/// current verifications the way OKF orders its trust tiers, lowest first.
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
pub enum TrustTier {
    Unverified,
    MachineConfirmed,
    HumanReviewed,
}

impl TrustTier {
    pub fn of(verifications: &[Verification]) -> TrustTier {
        verifications
            .iter()
            .filter(|v| v.current)
            .map(|v| {
                if v.is_human() {
                    TrustTier::HumanReviewed
                } else {
                    TrustTier::MachineConfirmed
                }
            })
            .max()
            .unwrap_or(TrustTier::Unverified)
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            TrustTier::Unverified => "unverified",
            TrustTier::MachineConfirmed => "machine-confirmed",
            TrustTier::HumanReviewed => "human-reviewed",
        }
    }
}

impl Verification {
    pub fn is_human(&self) -> bool {
        self.by.starts_with(HUMAN_ACTOR_PREFIX)
    }
}

/// The readable entries of the frontmatter `verified`, newest first. OKF lets
/// a single verifier be a bare mapping, read here as a one-entry list. An
/// entry without a non-empty `by` or a readable `at` is skipped rather than
/// reported, like any frontmatter. Without a `generated.at` to compare with,
/// every entry is current.
pub fn frontmatter_verifications(frontmatter: Option<&Value>) -> Vec<Verification> {
    let entries = match frontmatter.and_then(|fm| fm.get(FRONTMATTER_VERIFIED_KEY)) {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(entry @ Value::Object(_)) => vec![entry],
        _ => Vec::new(),
    };
    let changed_at = frontmatter_generated(frontmatter).and_then(|generated| generated.at);
    let mut verifications: Vec<Verification> = entries
        .into_iter()
        .filter_map(|entry| verification(entry, changed_at))
        .collect();
    verifications.sort_by_key(|v| std::cmp::Reverse(v.at));
    verifications
}

fn verification(entry: &Value, changed_at: Option<DateTime<Utc>>) -> Option<Verification> {
    let by = entry
        .get("by")?
        .as_str()
        .map(str::trim)
        .filter(|by| !by.is_empty())?;
    let at = frontmatter_timestamp(entry.get("at"))?;
    Some(Verification {
        by: by.to_string(),
        at,
        current: changed_at.is_none_or(|changed_at| at >= changed_at),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::json;

    fn at(rfc3339: &str) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339(rfc3339)
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn it_reads_a_list_of_entries() {
        let fm = json!({"verified": [
            {"by": "human:alice", "at": "2026-10-17T00:00:00Z"}
        ]});
        assert_eq!(
            frontmatter_verifications(Some(&fm)),
            vec![Verification {
                by: "human:alice".to_string(),
                at: at("2026-10-17T00:00:00Z"),
                current: true,
            }]
        );
    }

    #[test]
    fn it_reads_a_bare_mapping_as_a_one_entry_list() {
        let fm = json!({"verified": {"by": "human:alice", "at": "2026-10-17T00:00:00Z"}});
        assert_eq!(frontmatter_verifications(Some(&fm)).len(), 1);
    }

    #[test]
    fn it_orders_entries_newest_first_across_offsets() {
        let fm = json!({"verified": [
            {"by": "human:a", "at": "2026-10-17T09:00:00+09:00"},
            {"by": "human:b", "at": "2026-10-17T01:00:00Z"},
            {"by": "human:c", "at": "2026-10-16T23:00:00Z"}
        ]});
        let by: Vec<String> = frontmatter_verifications(Some(&fm))
            .into_iter()
            .map(|v| v.by)
            .collect();
        assert_eq!(by, vec!["human:b", "human:a", "human:c"]);
    }

    #[test]
    fn it_normalizes_the_time_to_utc() {
        let fm = json!({"verified": {"by": "human:a", "at": "2026-10-17T09:00:00+09:00"}});
        assert_eq!(
            frontmatter_verifications(Some(&fm))[0].at,
            at("2026-10-17T00:00:00Z")
        );
    }

    #[rstest]
    #[case::no_by(json!({"at": "2026-10-17T00:00:00Z"}))]
    #[case::blank_by(json!({"by": "  ", "at": "2026-10-17T00:00:00Z"}))]
    #[case::non_string_by(json!({"by": 1, "at": "2026-10-17T00:00:00Z"}))]
    #[case::no_at(json!({"by": "human:a"}))]
    #[case::no_offset(json!({"by": "human:a", "at": "2026-10-17T00:00:00"}))]
    #[case::non_string_at(json!({"by": "human:a", "at": 20261017}))]
    #[case::not_a_mapping(json!("human:a"))]
    fn it_skips_an_unreadable_entry(#[case] entry: Value) {
        let fm = json!({"verified": [entry, {"by": "human:ok", "at": "2026-10-17T00:00:00Z"}]});
        let by: Vec<String> = frontmatter_verifications(Some(&fm))
            .into_iter()
            .map(|v| v.by)
            .collect();
        assert_eq!(by, vec!["human:ok"]);
    }

    #[rstest]
    #[case::no_frontmatter(None)]
    #[case::no_key(Some(json!({"type": "Blog"})))]
    #[case::string(Some(json!({"verified": "yes"})))]
    #[case::null(Some(json!({"verified": null})))]
    fn it_has_no_verifications_without_readable_entries(#[case] fm: Option<Value>) {
        assert!(frontmatter_verifications(fm.as_ref()).is_empty());
    }

    #[rstest]
    #[case::none(json!({}), TrustTier::Unverified)]
    #[case::machine_only(
        json!({"verified": [{"by": "reference_agent/gemini-2.5-pro", "at": "2026-10-17T00:00:00Z"}]}),
        TrustTier::MachineConfirmed
    )]
    #[case::human_among_machines(
        json!({"verified": [
            {"by": "process:ci", "at": "2026-10-18T00:00:00Z"},
            {"by": "human:alice", "at": "2026-10-17T00:00:00Z"}
        ]}),
        TrustTier::HumanReviewed
    )]
    #[case::only_unreadable(
        json!({"verified": [{"by": "human:alice", "at": "yesterday"}]}),
        TrustTier::Unverified
    )]
    fn it_derives_the_trust_tier(#[case] fm: Value, #[case] expected: TrustTier) {
        assert_eq!(
            TrustTier::of(&frontmatter_verifications(Some(&fm))),
            expected
        );
    }

    #[rstest]
    #[case::before("2026-10-16T23:59:59Z", false)]
    #[case::same_instant("2026-10-17T09:00:00+09:00", true)]
    #[case::after("2026-10-17T00:00:01Z", true)]
    #[case::date_only("2026-10-17", true)]
    fn it_is_current_from_the_last_change_on(#[case] at: &str, #[case] expected: bool) {
        let fm = json!({
            "generated": {"by": "agent/1", "at": "2026-10-17T00:00:00Z"},
            "verified": {"by": "human:alice", "at": at}
        });
        assert_eq!(frontmatter_verifications(Some(&fm))[0].current, expected);
    }

    #[rstest]
    #[case::no_generated(json!(null))]
    #[case::no_at(json!({"by": "agent/1"}))]
    #[case::unreadable_at(json!({"by": "agent/1", "at": "yesterday"}))]
    fn it_is_current_without_a_time_of_the_last_change(#[case] generated: Value) {
        let fm = json!({
            "generated": generated,
            "verified": {"by": "human:alice", "at": "2020-01-01T00:00:00Z"}
        });
        assert!(frontmatter_verifications(Some(&fm))[0].current);
    }

    #[rstest]
    #[case::only_the_human_is_older(json!([
        {"by": "human:alice", "at": "2026-10-16T00:00:00Z"},
        {"by": "process:ci", "at": "2026-10-18T00:00:00Z"}
    ]), TrustTier::MachineConfirmed)]
    #[case::all_are_older(json!([
        {"by": "human:alice", "at": "2026-10-16T00:00:00Z"},
        {"by": "process:ci", "at": "2026-10-15T00:00:00Z"}
    ]), TrustTier::Unverified)]
    #[case::the_human_confirmed_again(json!([
        {"by": "human:alice", "at": "2026-10-16T00:00:00Z"},
        {"by": "human:alice", "at": "2026-10-19T00:00:00Z"}
    ]), TrustTier::HumanReviewed)]
    fn it_derives_the_tier_from_current_entries_alone(
        #[case] verified: Value,
        #[case] expected: TrustTier,
    ) {
        let fm = json!({
            "generated": {"by": "agent/1", "at": "2026-10-17T00:00:00Z"},
            "verified": verified
        });
        assert_eq!(
            TrustTier::of(&frontmatter_verifications(Some(&fm))),
            expected
        );
    }
}
