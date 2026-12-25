use std::collections::{BTreeSet, HashMap};

use crate::service::search::aliases::inbound_aliases;
use itertools::Itertools;
use scraps_libs::model::{key::ScrapKey, page_path::PagePath, scrap::Scrap};

#[derive(serde::Serialize, Clone, PartialEq, Debug)]
pub struct SerializeSearchIndexScrap {
    /// What a wiki-link to the scrap holds: its path without `.md`.
    key: String,
    /// The name a search result shows: the title under its context.
    link_title: String,
    url_path: String,
    tags: Vec<String>,
    /// The names other scraps link to this one by.
    aliases: Vec<String>,
    headings: Vec<String>,
    description: Option<String>,
}

impl SerializeSearchIndexScrap {
    fn new(
        scrap: &Scrap,
        aliases: &HashMap<ScrapKey, BTreeSet<String>>,
    ) -> SerializeSearchIndexScrap {
        let link_title = match scrap.ctx() {
            Some(ctx) => format!("{ctx}/{}", scrap.title()),
            None => scrap.title().to_string(),
        };
        SerializeSearchIndexScrap {
            key: scrap.self_key().to_string(),
            link_title,
            url_path: PagePath::of_scrap(&scrap.self_key()).to_url_path(),
            tags: scrap.tags().iter().map(ToString::to_string).collect(),
            aliases: aliases
                .get(&scrap.self_key())
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            headings: scrap.headings().iter().map(|h| h.text.clone()).collect(),
            description: scrap.description().map(str::to_string),
        }
    }
}

#[derive(serde::Serialize, PartialEq, Debug)]
pub struct SearchIndexScrapsTera(Vec<SerializeSearchIndexScrap>);

impl SearchIndexScrapsTera {
    pub fn new(scraps: &[Scrap]) -> SearchIndexScrapsTera {
        let aliases = inbound_aliases(scraps);
        let serialize_scraps = scraps
            .iter()
            .map(|scrap| SerializeSearchIndexScrap::new(scrap, &aliases));

        SearchIndexScrapsTera(serialize_scraps.collect_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_names_a_scrap_by_its_title_under_its_context() {
        let scraps = [
            Scrap::new(
                "orders",
                &Some("tables".into()),
                "---\ntitle: Customer Orders\n---\n",
            ),
            Scrap::new("revenue", &Some("metrics".into()), ""),
            Scrap::new("glossary", &None, "---\ntitle: Glossary of Terms\n---\n"),
        ];

        let index = SearchIndexScrapsTera::new(&scraps);

        let rows: Vec<(&str, &str, &str)> = index
            .0
            .iter()
            .map(|s| (s.link_title.as_str(), s.key.as_str(), s.url_path.as_str()))
            .collect();
        assert_eq!(
            rows,
            vec![
                (
                    "tables/Customer Orders",
                    "tables/orders",
                    "scraps/tables/orders.html"
                ),
                (
                    "metrics/revenue",
                    "metrics/revenue",
                    "scraps/metrics/revenue.html"
                ),
                ("Glossary of Terms", "glossary", "scraps/glossary.html"),
            ]
        );
    }

    #[test]
    fn it_carries_what_the_search_command_matches() {
        let scraps = [
            Scrap::new(
                "Sourdough",
                &Some("Bread".into()),
                "---\ndescription: Bread raised by wild yeast.\n---\n\n#[[Baking]]\n\n## Feeding the starter\n\nBody text.\n",
            ),
            Scrap::new(
                "Reading list",
                &None,
                "[[Bread/Sourdough|天然酵母パン]] [levain](/Bread/Sourdough.md) [[Bread/Sourdough|levain]]",
            ),
        ];

        let index = SearchIndexScrapsTera::new(&scraps);

        let sourdough = &index.0[0];
        assert_eq!(sourdough.tags, ["Baking"]);
        assert_eq!(sourdough.aliases, ["levain", "天然酵母パン"]);
        assert_eq!(sourdough.headings, ["Feeding the starter"]);
        assert_eq!(
            sourdough.description.as_deref(),
            Some("Bread raised by wild yeast.")
        );
    }
}
