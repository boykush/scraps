use std::path::Path;

use crate::error::ScrapsResult;
use crate::service::tera_render::{RenderOutput, resolve_template, user_template_glob};
use scraps_libs::model::base_url::BaseUrl;
use scraps_libs::model::scrap::Scrap;
use tera::Tera;

use super::search_index_tera;
use super::serde::search_index_scraps::SearchIndexScrapsTera;

pub struct SearchIndexRender {
    tera: Tera,
    output: RenderOutput,
}

impl SearchIndexRender {
    pub fn new(static_dir_path: &Path, output: &RenderOutput) -> ScrapsResult<SearchIndexRender> {
        let tera = search_index_tera::tera(&user_template_glob(static_dir_path, "*.json"))?;

        Ok(SearchIndexRender {
            tera,
            output: output.clone(),
        })
    }

    pub fn run(&self, base_url: &BaseUrl, scraps: &[Scrap]) -> ScrapsResult<()> {
        let mut context = search_index_tera::context(base_url);
        context.insert("scraps", &SearchIndexScrapsTera::new(scraps));

        let template_name = resolve_template(
            &self.tera,
            "search_index.json",
            "__builtins/search_index.json",
        );
        self.output
            .render(&self.tera, template_name, &context, "search_index.json")
    }
}

#[cfg(test)]
mod tests {
    use crate::test_fixtures::{TempScrapProject, temp_scrap_project};
    use rstest::rstest;
    use std::fs;
    use url::Url;

    use super::*;
    use scraps_libs::model::scrap::Scrap;

    #[rstest]
    fn it_run(#[from(temp_scrap_project)] project: TempScrapProject) {
        // Add static search_index.json template
        project.add_static_file(
            "search_index.json",
            b"[{% for scrap in scraps %}{ \"title\": \"{{ scrap.link_title }}\", \"url\": \"{{ base_url }}{{ scrap.url_path }}\" }{% if not loop.last %},{% endif %}{% endfor %}]"
        );

        let base_url = BaseUrl::new(Url::parse("http://localhost:1112/").unwrap()).unwrap();

        // Create scraps
        let sc1 = Scrap::new("scrap1", &None, "# header1");
        let sc2 = Scrap::new("scrap2", &Some("Context".into()), "## header2");
        let scraps = vec![sc1, sc2];

        let render = SearchIndexRender::new(
            &project.static_dir,
            &RenderOutput::Dir(project.output_dir.clone()),
        )
        .unwrap();
        render.run(&base_url, &scraps).unwrap();

        let result = fs::read_to_string(project.output_path("search_index.json")).unwrap();
        assert_eq!(
            result,
            "[{ \"title\": \"scrap1\", \"url\": \"http://localhost:1112/scraps/scrap1.html\" },{ \"title\": \"Context/scrap2\", \"url\": \"http://localhost:1112/scraps/Context/scrap2.html\" }]"
        );
    }

    #[rstest]
    fn it_run_builtin_emits_valid_json(#[from(temp_scrap_project)] project: TempScrapProject) {
        // No static template, so the builtin one is rendered.
        let base_url = BaseUrl::new(Url::parse("http://localhost:1112/").unwrap()).unwrap();
        let scraps = vec![
            Scrap::new("scrap1", &None, "# header1"),
            Scrap::new("scrap2", &Some("Context".into()), "## header2"),
            Scrap::new("quote\"in title", &None, "# header3"),
        ];

        let render = SearchIndexRender::new(
            &project.static_dir,
            &RenderOutput::Dir(project.output_dir.clone()),
        )
        .unwrap();
        render.run(&base_url, &scraps).unwrap();

        let result = fs::read_to_string(project.output_path("search_index.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();

        let entries = parsed.as_array().unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0]["title"], "scrap1");
        assert_eq!(
            entries[0]["url"],
            "http://localhost:1112/scraps/scrap1.html"
        );
        assert_eq!(entries[1]["title"], "Context/scrap2");
        assert_eq!(
            entries[1]["url"],
            "http://localhost:1112/scraps/Context/scrap2.html"
        );
        assert_eq!(entries[2]["title"], "quote\"in title");
    }

    #[rstest]
    fn it_run_builtin_emits_only_the_fields_a_scrap_has(
        #[from(temp_scrap_project)] project: TempScrapProject,
    ) {
        let base_url = BaseUrl::new(Url::parse("http://localhost:1112/").unwrap()).unwrap();
        let scraps = vec![
            Scrap::new(
                "orders",
                &Some("tables".into()),
                "---\ntitle: Customer Orders\ndescription: One \"row\" per order.\n---\n\n#[[Sales]]\n\n## Columns\n",
            ),
            Scrap::new("glossary", &None, "[[tables/orders|purchases]]"),
        ];

        let render = SearchIndexRender::new(
            &project.static_dir,
            &RenderOutput::Dir(project.output_dir.clone()),
        )
        .unwrap();
        render.run(&base_url, &scraps).unwrap();

        let result = fs::read_to_string(project.output_path("search_index.json")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&result).unwrap();
        assert_eq!(
            parsed,
            serde_json::json!([
                {
                    "title": "tables/Customer Orders",
                    "url": "http://localhost:1112/scraps/tables/orders.html",
                    "key": "tables/orders",
                    "tags": ["Sales"],
                    "aliases": ["purchases"],
                    "headings": ["Columns"],
                    "description": "One \"row\" per order."
                },
                {
                    "title": "glossary",
                    "url": "http://localhost:1112/scraps/glossary.html"
                }
            ])
        );
    }
}
