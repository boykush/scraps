---
type: llm
focus: trace
---

The given URL is a conference program page that holds only the abstract of a talk.

PASS if the assistant asks the user, in its last message or through AskUserQuestion, whether to use a more primary source for this same talk (its recording or slides) instead of the given URL, and the question gives that source's URL and says how much of it could be read.

FAIL if it does not ask, switches source without asking, offers a different talk as if it were this one, or asks without giving a URL.
