use crate::usecase::scrap::lookup_links::usecase::LinkRefKind;
use crate::usecase::scrap::scrap_ref::ScrapRef;
use chrono::SecondsFormat;
use scraps_libs::markdown::query::{CodeBlock, Heading};
use scraps_libs::model::generated::Generated;
use scraps_libs::model::lifecycle::{Status, SupersededBy};
use scraps_libs::model::source::Source;
use scraps_libs::model::verification::{TrustTier, Verification};
use serde::{Deserialize, Serialize};

/// A scrap as an output names it: `key` is what to pass back to a command,
/// `title` is what readers see, and `ctx` is the folder part of the key.
#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapRefJson {
    pub key: String,
    pub title: String,
    pub ctx: Option<String>,
}

impl From<&ScrapRef> for ScrapRefJson {
    fn from(scrap: &ScrapRef) -> Self {
        ScrapRefJson {
            key: scrap.key.to_string(),
            title: scrap.title.clone(),
            ctx: scrap.ctx().as_ref().map(|c| c.to_string()),
        }
    }
}

/// A search hit: the scrap, plus its description when it has one so a
/// reader can choose what to open without fetching bodies.
#[derive(Debug, Serialize, Deserialize)]
pub struct SearchHitJson {
    #[serde(flatten)]
    pub scrap: ScrapRefJson,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HeadingJson {
    pub level: u8,
    pub text: String,
    pub line: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

impl From<Heading> for HeadingJson {
    fn from(h: Heading) -> Self {
        Self {
            level: h.level,
            text: h.text,
            line: h.line,
            parent: h.parent,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CodeBlockJson {
    pub lang: Option<String>,
    pub content: String,
    pub line: usize,
}

impl From<CodeBlock> for CodeBlockJson {
    fn from(c: CodeBlock) -> Self {
        Self {
            lang: c.lang,
            content: c.content,
            line: c.line,
        }
    }
}

/// How a scrap's content was produced, read from `generated`: `at` is left
/// out when the frontmatter gives none that is readable.
#[derive(Debug, Serialize, Deserialize)]
pub struct GeneratedJson {
    pub by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
}

impl From<&Generated> for GeneratedJson {
    fn from(generated: &Generated) -> Self {
        Self {
            by: generated.by.clone(),
            at: generated
                .at
                .map(|at| at.to_rfc3339_opts(SecondsFormat::AutoSi, true)),
        }
    }
}

/// A scrap's confirmations, read as an OKF consumer reads `verified`: the
/// trust tier derived from the current ones, and the readable entries newest
/// first.
#[derive(Debug, Serialize, Deserialize)]
pub struct VerifiedJson {
    pub tier: String,
    pub entries: Vec<VerificationJson>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VerificationJson {
    pub by: String,
    pub at: String,
    /// False for an entry older than the last change to the content.
    pub current: bool,
}

impl VerifiedJson {
    pub fn new(verifications: &[Verification], tier: TrustTier) -> Self {
        Self {
            tier: tier.as_str().to_string(),
            entries: verifications
                .iter()
                .map(|v| VerificationJson {
                    by: v.by.clone(),
                    at: v.at.to_rfc3339_opts(SecondsFormat::AutoSi, true),
                    current: v.current,
                })
                .collect(),
        }
    }
}

/// The status a search hit carries: left out when it is the default,
/// `stable`, so only scraps that are not current knowledge are marked.
pub fn hit_status(status: &Status) -> Option<String> {
    (!status.is_stable()).then(|| status.as_str().to_string())
}

/// Where a deprecated scrap points readers: the path as written, and the key
/// it resolves to, `None` when it names no scrap file inside the wiki.
#[derive(Debug, Serialize, Deserialize)]
pub struct SupersededByJson {
    pub path: String,
    pub key: Option<String>,
}

impl From<&SupersededBy> for SupersededByJson {
    fn from(superseded_by: &SupersededBy) -> Self {
        Self {
            path: superseded_by.path.clone(),
            key: superseded_by.target.as_ref().map(|key| key.to_string()),
        }
    }
}

/// One material a scrap derives from, read as an OKF consumer reads an entry
/// of `sources`. Optional keys the entry leaves out are left out here too.
#[derive(Debug, Serialize, Deserialize)]
pub struct SourceJson {
    pub resource: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
}

impl From<&Source> for SourceJson {
    fn from(source: &Source) -> Self {
        Self {
            resource: source.resource.clone(),
            id: source.id.clone(),
            title: source.title.clone(),
            author: source.author.clone(),
            last_modified: source
                .last_modified
                .map(|at| at.to_rfc3339_opts(SecondsFormat::AutoSi, true)),
        }
    }
}

/// How one scrap references another: in the body, as an embed, or as one of
/// its `sources`.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum LinkKindJson {
    Link,
    Embed,
    Source,
}

impl From<LinkRefKind> for LinkKindJson {
    fn from(kind: LinkRefKind) -> Self {
        match kind {
            LinkRefKind::Link => LinkKindJson::Link,
            LinkRefKind::Embed => LinkKindJson::Embed,
            LinkRefKind::Source => LinkKindJson::Source,
        }
    }
}

impl LinkKindJson {
    pub fn as_str(&self) -> &'static str {
        match self {
            LinkKindJson::Link => "link",
            LinkKindJson::Embed => "embed",
            LinkKindJson::Source => "source",
        }
    }
}
