---
name: verify
description: Re-check an existing page of this Scraps wiki against today's primary sources, fix what has changed with the user's agreement, and record the check in the page's `verified` frontmatter. A comprehension check is optional, and passing it adds the user's own entry. When no page is named, takes stock of the wiki first and proposes the pages most worth checking. Use this whenever the user wants to know whether pages are still current, take stock or inventory of the wiki, update old pages to the latest, or re-check what a page says, even if they do not name a page. For a new page use learn. Broken or moved external links are out of scope.
argument-hint: "[page]"
---

# Verify

Check one existing page against how things stand today, fix what has changed, and record who stands behind the result.

A page was right when it was written, but what it describes moves on: tools are renamed, options are removed, recommendations change. Two different things can be confirmed about it, and each has its own `verified` entry. Yours, written as an agent, says the page matches its sources today; every run works toward it, and it is the date the next `verify` counts from. The user's, written `human:`, says they understand what the page says; it takes a comprehension check, which the user may skip. The two outcomes are the ones a new page starts with: a passed check leaves both entries, as `learn` does, and a skipped one leaves only yours, as `digest` does. Skipping costs nothing but that entry, so a correction that asks nothing of the user's understanding can be made without quizzing them, and the record still does not claim an understanding nobody checked. A run where every claim still holds, and only your entry is added, has ended correctly.

Hold the dialogue and write in the user's language.

## Boundaries

- One run verifies one page. Name the other candidates for later runs.
- State a change as fact only after checking it in a primary source: official documentation, the repository, release notes, the changelog.
- Change only the page being verified. A change that belongs on another page, or something new that the page never covered, becomes a candidate for `learn`.
- Check a page about a source (an article, book, or talk) against that source as it stands today, not against the world. It records what the source said, so a claim is changed only when the source itself was revised: slides replaced, a post edited. That the world has moved on does not make it wrong.
- Check what the page says, not whether its links still resolve: note a broken or moved external link in the report and leave it. Do not widen the work into tidying the wiki.
- The check against the sources is never skipped. Add your own `verified` entry only when no claim is left changed, gone or unchecked on the page.
- Add the user's entry only beside yours, and only when they passed the comprehension check in this run. Agreeing to an edit, or saying that they know the page, is not passing it.
- Never delete a page the user no longer follows: retire it (see "Retire a page") so the links to it keep resolving.

## Asking the user

Follow `learn`'s "Asking the user" (`../learn/SKILL.md`).

## 1. Pick the page

If the user named a page, read it with `scraps get "<key>" --json` and go to step 2.

Otherwise take stock and propose:

1. Gather two pools, since neither alone finds the pages that drift:
   - pages about things that change quickly: tools, services, and their features. If the wiki types its pages, list them with `scraps type list --json` and `scraps type scraps "<type>" --json`.
   - pages not checked for a while: `scraps verified --by machine --older-than 180 --json` lists those whose newest check by an agent or process is more than that many days old, oldest first. A page never checked is not in that list; date it in the next step.
2. Date each page by when it was last checked against its sources. A page with a `verified` entry by an agent or process counts from the newest one; a `human:` entry says the user stood behind the page, not that anyone compared it with a source, so it does not count here. A page never checked counts from when its content last changed: a bulk edit of frontmatter or links touches many pages at once and makes them look fresh, so look past such commits in `git log --format='%as %s' -- <file>`.
3. Read `scraps get "<key>" --json body,type,verified,status` and drop pages with no claims to check, such as a stub with an empty body, and pages whose `status` is `deprecated`: they are kept for their links, not kept current. Rank what remains, highest first:
   - pages about things that change quickly, oldest check first
   - pages the user is working near now (`git log --since="1 month ago" --name-only --format=`)
   - pages many others depend on (`scraps backlinks "<key>" --json`)
4. Present three to five candidates with why each is likely to have drifted, and let the user pick one. If the user says they are no longer interested in a candidate as a whole, offer to retire it instead.

## 2. Check the page against today

1. Read the page and what it was written from: its `sources` and `resource`. Open the current primary source for each.
2. Split the page into its claims: the gist, each bullet, each stated fact.
3. Sort each claim into one of:
   - holds: today's primary source still says this
   - changed: the thing still exists, but the claim no longer matches
   - gone: the thing was removed, deprecated, or replaced
   - unchecked: no primary source could confirm it either way
4. Note in passing anything important the page never covered. It is not part of this run.

If every claim holds, go to step 5, or to step 4 first when the user asked for the comprehension check.

## 3. Settle the changes with the user

Explain each changed or gone claim: what the page says, what is true now, since when, and where you confirmed it. Anchor the explanation on the page itself and the pages it links to, which the user already knows. Then, without editing yet, propose:

- the new wording of each such claim, as close to the page's own as the facts allow, or its removal. When a claim mixes a part that holds with a part that is gone, offer both trimming it and removing it
- what to do with each unchecked claim: remove it, or leave it, in which case the page gets no `verified` entry in this run
- the primary sources to add to `sources`, when one was used that the page does not list

Stop there for the user's questions and their agreement to the edits. When the user no longer keeps a claim, offer to remove it; when they are no longer interested in the page as a whole, or would remove its gist, offer to retire the page instead.

In the same message, decide whether to offer the comprehension check:

- A change to what the page means, in its gist or in how it relates to another page: ask once whether they want to be quizzed on it, saying that a pass adds their own entry and a skip leaves only yours.
- Only mechanical changes, such as a renamed option, a version number, or wording brought in line with the source without changing what the page means: do not ask. Skip the check, and say in the report that you did.

The user can ask for the check in any run, whatever changed.

## 4. Check comprehension, if the user wants it

Skip this step unless the user took the offer or asked for the check themselves.

Check the page as it will read after the agreed edits, since the user's entry stands for the whole page: its gist and up to three connections, the changed claims first. Follow `learn`'s step 3 (`../learn/SKILL.md`) for the question shapes, for the "I don't know" and "Not interested" ways out, and for explaining a point again about once. Ask for the gist in the user's own words only when the gist changed; their sentences then become the page's gist.

- Every point passed: the user's entry is added in step 5.
- A point that still does not pass, or an "I don't know" that stays one: the user's entry is not added. The agreed edits and your own entry stand, since they rest on the sources and not on the answers.
- "Not interested": offer to remove that claim. If the user keeps it, the page as a whole was not passed, so their entry is not added.

The user may stop the check at any point; treat that as a skip.

## Retire a page

When the user has lost interest in a page and will not keep it up, retire it rather than verify or delete it. This replaces steps 2 to 5 for that page.

1. Unless the user already said so, confirm that the page is to be kept for its links and history but no longer kept current, and ask whether another page now covers its subject: search with `scraps search` and propose a candidate, but do not create one.
2. Set the frontmatter `status: deprecated`. When a page replaces it, add `superseded_by` with that page's `.md` path, from the wiki root with a leading `/` (for example `/Zed.md`).
3. Leave the body, `verified` and the other keys as they are, and add no `verified` entry: a retired page is not confirmed as current.
4. Check with `scraps get "<key>" --json status,superseded_by`: `status` is `deprecated`, and `superseded_by.key` is the replacement's key when one was named.
5. Report the page as retired, with its replacement if any, and go to step 6's diff check.

## 5. Edit the page

1. Apply only the edits the user agreed to. Follow `learn`'s step 5 for how a page is written; keep the page's existing structure and wording elsewhere.
2. Add to the top of the frontmatter's `verified` list, each with the current time and its offset (`date -Iseconds`):
   - your own entry, if no claim is left changed, gone or unchecked. `by` is you as an agent, written `<producer>/<version>` (for example `claude-code/<model id>`).
   - above it, the user's entry, if they passed step 4. Take the actor from project instructions; if they name none, ask the user once for a `human:<id>`.

   ```yaml
   verified:
     - by: human:<id>          # only after a passed comprehension check
       at: 2026-11-12T21:00:00+09:00
     - by: <producer>/<version>
       at: 2026-11-12T21:00:00+09:00
   ```

   Keep earlier entries; they are the history of confirmations. An earlier `human:` entry keeps its own date, so `recall` still brings the page back by when the user last showed they understand it.
3. If a claim is still changed, gone or unchecked, keep the agreed edits and add no entry at all: the page is not checked until it is.

## 6. Check

1. Confirm the entries with `scraps get "<key>" --json verified`: each one you added is listed. The tier is `human-reviewed` when any entry is by a person, an earlier one included, and `machine-confirmed` otherwise.
2. Run `scraps lint --rule broken-link --rule source-has-page`.
3. Read the diff and confirm that only this page changed.
4. Report: what was retired, which claims hold, what changed and why, what was removed, what is still unchecked, who the new entries are by and whether the comprehension check was passed, not passed or skipped, and the candidates for later runs (other pages, and what the page never covered) with the skill to use for each (`verify` or `learn`).
