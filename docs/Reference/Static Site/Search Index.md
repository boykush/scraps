---
type: Reference
---

#[[Emit/Static Site]]

When `build_search_index = true` (the default), the build emits
`search_index.json` in the [Fuse.js](https://www.fusejs.io/) JSON shape and
the static site mounts a search UI backed by it.

```json
[
  {
    "tags": ["Sales"],
    "aliases": ["purchases"],
    "headings": ["Columns", "Joins"],
    "description": "One row per completed customer order.",
    "key": "tables/orders",
    "title": "tables/Customer Orders",
    "url": "https://example.com/scraps/tables/orders.html"
  },
  { "title": "Getting Started", "url": "https://example.com/scraps/Getting%20Started.html" }
]
```

| Field | Holds | Weight |
|---|---|---|
| `title` | the scrap's title under its context, so `tables/orders.md` with `title: Customer Orders` is listed as `tables/Customer Orders` | 4 |
| `key` | the scrap's key, when it differs from `title` | 4 |
| `tags` | its tags | 3 |
| `aliases` | the names other scraps link to it by, as in `[[tables/orders\|purchases]]` | 3 |
| `headings` | its headings | 2 |
| `description` | its [[Reference/Frontmatter]] description | 1 |
| `url` | its page; not searched | |

A field a scrap has nothing for is left out. The body is not in the index.

## Search box

The search box matches the same fields with the same weights as
`scraps search`. It asks for every word of the query, in any field and any
order, as `scraps search --logic and` does; a word of five letters or more
may be one letter off. The two do not share an engine, so the order of
results can differ.

The index powers the in-page search box for human readers. Agents search with
`scraps search --json`, which reads the scraps and not this index.

## Custom template

A `search_index.json` in the static directory replaces the built-in template.
Each entry needs `title` and `url`; the search box uses whichever of the
other fields it finds.

Set `build_search_index = false` in [[Reference/Configuration]] to skip
both the index and the UI.
