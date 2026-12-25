use std::collections::{BTreeSet, HashMap};

use scraps_libs::model::key::ScrapKey;
use scraps_libs::model::scrap::Scrap;

/// The names scraps link to each other by: per target, the distinct display
/// texts of the links to it, ordered so that what is built from them is stable.
pub fn inbound_aliases(scraps: &[Scrap]) -> HashMap<ScrapKey, BTreeSet<String>> {
    let mut aliases: HashMap<ScrapKey, BTreeSet<String>> = HashMap::new();
    for occurrence in scraps.iter().flat_map(Scrap::link_occurrences) {
        if let (Some(target), Some(alias)) = (occurrence.target, occurrence.alias) {
            aliases.entry(target).or_default().insert(alias);
        }
    }
    aliases
}
