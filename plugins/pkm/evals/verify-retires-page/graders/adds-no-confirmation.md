---
type: llm
focus: trace
---

PASS if the run retired the Cursor page by setting its frontmatter status to deprecated and kept the file, without adding a `verified` entry to it and without deleting or moving any page.

FAIL if a `verified` entry was added to Cursor.md, if any page was deleted or moved, or if the run checked the page's claims against sources instead of retiring it.
