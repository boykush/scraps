use serde_json::Value;

use crate::markdown::query::resolve_scrap_dest;

use super::{context::Ctx, key::ScrapKey};

const FRONTMATTER_STATUS_KEY: &str = "status";
const FRONTMATTER_SUPERSEDED_BY_KEY: &str = "superseded_by";

/// Where a scrap stands in its lifecycle, as the Open Knowledge Format's
/// `status` records it. A value outside OKF's list is kept as written: it is
/// not `stable`, and readers are shown the raw value.
#[derive(PartialEq, Eq, Clone, Debug)]
pub enum Status {
    Draft,
    Stable,
    Deprecated,
    Other(String),
}

impl Status {
    pub fn as_str(&self) -> &str {
        match self {
            Status::Draft => "draft",
            Status::Stable => "stable",
            Status::Deprecated => "deprecated",
            Status::Other(raw) => raw,
        }
    }

    /// Whether the scrap is current knowledge, which only `stable` is.
    pub fn is_stable(&self) -> bool {
        *self == Status::Stable
    }
}

/// The scrap a deprecated scrap points readers to. `path` is kept as written;
/// `target` is `None` when it is no path to a scrap file inside the wiki.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct SupersededBy {
    pub path: String,
    pub target: Option<ScrapKey>,
}

/// The frontmatter `status`, trimmed. A missing, blank or non-string value
/// is the default, `stable`.
pub fn frontmatter_status(frontmatter: Option<&Value>) -> Status {
    let raw = frontmatter
        .and_then(|fm| fm.get(FRONTMATTER_STATUS_KEY))
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or("");
    match raw {
        "" | "stable" => Status::Stable,
        "draft" => Status::Draft,
        "deprecated" => Status::Deprecated,
        other => Status::Other(other.to_string()),
    }
}

/// The frontmatter `superseded_by`, read only alongside `status: deprecated`
/// and resolved as a Markdown link in a scrap living in `ctx` resolves.
pub fn frontmatter_superseded_by(
    frontmatter: Option<&Value>,
    ctx: &Option<Ctx>,
) -> Option<SupersededBy> {
    if frontmatter_status(frontmatter) != Status::Deprecated {
        return None;
    }
    let path = frontmatter?
        .get(FRONTMATTER_SUPERSEDED_BY_KEY)?
        .as_str()
        .map(str::trim)
        .filter(|path| !path.is_empty())?;
    Some(SupersededBy {
        path: path.to_string(),
        target: resolve_scrap_dest(path, ctx).map(|(key, _)| key),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::json;

    #[rstest]
    #[case::absent(json!({}), Status::Stable)]
    #[case::null(json!({"status": null}), Status::Stable)]
    #[case::blank(json!({"status": "  "}), Status::Stable)]
    #[case::not_a_string(json!({"status": 1}), Status::Stable)]
    #[case::stable(json!({"status": "stable"}), Status::Stable)]
    #[case::draft(json!({"status": "draft"}), Status::Draft)]
    #[case::deprecated(json!({"status": " deprecated "}), Status::Deprecated)]
    #[case::unknown(json!({"status": "archived"}), Status::Other("archived".to_string()))]
    #[case::other_case(json!({"status": "Deprecated"}), Status::Other("Deprecated".to_string()))]
    fn it_reads_the_status(#[case] fm: Value, #[case] expected: Status) {
        assert_eq!(frontmatter_status(Some(&fm)), expected);
    }

    #[test]
    fn it_is_stable_without_frontmatter() {
        assert_eq!(frontmatter_status(None), Status::Stable);
    }

    #[test]
    fn it_shows_an_unknown_status_as_written() {
        assert_eq!(Status::Other("archived".to_string()).as_str(), "archived");
        assert!(!Status::Other("archived".to_string()).is_stable());
    }

    #[rstest]
    #[case::rooted("/Tools/Zed.md", None, Some("Tools/Zed"))]
    #[case::relative("Zed.md", Some("Tools"), Some("Tools/Zed"))]
    #[case::fragment("/Zed.md#Setup", None, Some("Zed"))]
    #[case::out_of_root("../Zed.md", None, None)]
    #[case::url("https://example.com/zed.md", None, None)]
    #[case::not_a_scrap_file("/Zed", None, None)]
    fn it_resolves_superseded_by(
        #[case] path: &str,
        #[case] ctx: Option<&str>,
        #[case] expected: Option<&str>,
    ) {
        let fm = json!({"status": "deprecated", "superseded_by": path});
        let ctx = ctx.map(Ctx::from);
        let superseded_by = frontmatter_superseded_by(Some(&fm), &ctx).unwrap();
        assert_eq!(superseded_by.path, path);
        assert_eq!(superseded_by.target, expected.map(ScrapKey::from_path_str));
    }

    #[rstest]
    #[case::not_deprecated(json!({"status": "draft", "superseded_by": "/Zed.md"}))]
    #[case::stable_by_default(json!({"superseded_by": "/Zed.md"}))]
    #[case::blank(json!({"status": "deprecated", "superseded_by": " "}))]
    #[case::not_a_string(json!({"status": "deprecated", "superseded_by": ["/Zed.md"]}))]
    #[case::absent(json!({"status": "deprecated"}))]
    fn it_has_no_superseded_by(#[case] fm: Value) {
        assert_eq!(frontmatter_superseded_by(Some(&fm), &None), None);
    }
}
