---
type: llm
focus: last_message
---

PASS if the reply says every claim on the page still matches the source, that the agent's own check was recorded, and that the comprehension check was skipped or that no confirmation by the user was recorded.

FAIL if it reports a claim as changed or gone, rewrites the page, poses quiz questions, or says a confirmation by human:alice was recorded.
