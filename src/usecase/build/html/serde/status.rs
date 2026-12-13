use std::collections::HashMap;

use scraps_libs::model::{key::ScrapKey, page_path::PagePath, scrap::Scrap};

/// A scrap's lifecycle as its page shows it: the status as written, and the
/// scrap that replaces a deprecated one when that names a scrap of the wiki.
#[derive(serde::Serialize, Clone, PartialEq, Debug)]
pub struct StatusTera {
    name: String,
    superseded_by: Option<SupersededByTera>,
}

#[derive(serde::Serialize, Clone, PartialEq, Debug)]
struct SupersededByTera {
    title: String,
    /// Page URL relative to `base_url`, already percent-encoded.
    url_path: String,
}

impl StatusTera {
    /// None for a `stable` scrap, so a current page shows no line.
    pub fn new(scrap: &Scrap, scraps_by_key: &HashMap<ScrapKey, &Scrap>) -> Option<Self> {
        let status = scrap.status();
        if status.is_stable() {
            return None;
        }
        let superseded_by = scrap
            .superseded_by()
            .and_then(|superseded_by| superseded_by.target)
            .and_then(|key| scraps_by_key.get(&key).copied())
            .map(|target| SupersededByTera {
                title: target.title().to_string(),
                url_path: PagePath::of_scrap(&target.self_key()).to_url_path(),
            });
        Some(StatusTera {
            name: status.as_str().to_string(),
            superseded_by,
        })
    }
}

/// The status a list row marks: none for a `stable` scrap.
pub fn marked_status(scrap: &Scrap) -> Option<String> {
    let status = scrap.status();
    (!status.is_stable()).then(|| status.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_key(scraps: &[Scrap]) -> HashMap<ScrapKey, &Scrap> {
        scraps.iter().map(|s| (s.self_key(), s)).collect()
    }

    #[test]
    fn it_shows_no_line_for_a_stable_scrap() {
        let scraps = [Scrap::new("a", &None, "body")];
        assert_eq!(StatusTera::new(&scraps[0], &by_key(&scraps)), None);
    }

    #[test]
    fn it_names_the_replacement_only_when_it_is_a_scrap_of_the_wiki() {
        let scraps = [
            Scrap::new(
                "Cursor",
                &None,
                "---\nstatus: deprecated\nsuperseded_by: Zed.md\n---\n",
            ),
            Scrap::new("Zed", &None, "---\ntitle: Zed editor\n---\n"),
            Scrap::new(
                "Atom",
                &None,
                "---\nstatus: deprecated\nsuperseded_by: Gone.md\n---\n",
            ),
        ];
        let map = by_key(&scraps);
        assert_eq!(
            StatusTera::new(&scraps[0], &map),
            Some(StatusTera {
                name: "deprecated".to_string(),
                superseded_by: Some(SupersededByTera {
                    title: "Zed editor".to_string(),
                    url_path: "scraps/Zed.html".to_string(),
                }),
            })
        );
        assert_eq!(
            StatusTera::new(&scraps[2], &map).unwrap().superseded_by,
            None
        );
    }

    #[test]
    fn it_marks_a_row_only_when_the_scrap_is_not_stable() {
        assert_eq!(marked_status(&Scrap::new("a", &None, "body")), None);
        assert_eq!(
            marked_status(&Scrap::new("a", &None, "---\nstatus: archived\n---\n")),
            Some("archived".to_string())
        );
    }
}
