---
name: digest
description: Write one page about an article, blog post, news item, release note, or talk (slides) from its URL into this Scraps wiki, without dialogue - a short summary of what the source says, linked to the pages the wiki already has. Use this when the user hands over the URL of something they read or want to keep up with and asks to put it in the wiki, record it, or summarize and keep it; write it through without asking for confirmation, except to ask which source to use when the URL turns out to be about a more primary one. For anything the user wants to understand, or for a page whose subject is a term, tool, or product, use learn instead.
argument-hint: "[url]"
---

# Digest

Take the URL of an article or talk and write one page about that source, start to finish, without dialogue. The one exception is the choice of source in step 1.

Digest is for keeping up with incoming material. The page records what the source says and which of the wiki's pages the source itself refers to, so the user can take it in quickly. It does not claim the user understood it; that is `learn`'s job. The subject is therefore always the source itself (who said what, and where), never a term or a tool. A page named after a concept stands for something the user understood, and only `learn` writes those.

Apart from that choice, do not ask questions along the way. Where judgment could go either way, decide by the rules here and record the decision in the report. If the rules do not decide it, leave that part unwritten and report it. The user can read a diff and fix it, but an understanding that was silently added goes unnoticed.

## Scope

Digest handles URLs where the page's subject is the source itself: technical blog posts, news articles, talks, release notes, and explanatory pages of official documentation.

When the URL points at the official site of a tool or product, the subject is the thing rather than the source (the Scalafix site becomes a page named Scalafix). Hand those to `learn`, along with any URL you cannot classify.

## Boundaries

- Do not change existing pages at all. Connect only through links from the new page; backlinks are computed automatically. Turning mentions in existing pages into links needs a judgment of context (some languages have no word boundaries), which `learn` makes together with the user in its step 6.
- One page per source. Given several URLs, write them one at a time and never merge them into one page.
- Do not also create pages for the concepts the source mentions.
- Do not create pages for people, organizations, or publications. Without an existing page, write them as plain text.
- Do not create tags. If no existing tag fits, shorten the tag line.
- Do not widen the work into tidying or auditing the wiki.

## 1. Read the source and the ground

1. Fetch the URL and settle which source the page is about, before any other work. The URL is often one step away from what the user wants to keep: a program page that only announces a talk, news coverage of an announcement, a translation, summary, or repost of someone's article.
   - When the content originates at the URL, it is the source: go on without asking. An article that makes its own argument is its own source, however many others it cites.
   - Otherwise look for the more primary source: for a talk, its slides or recording; for the rest, the original article, announcement, or paper. Follow the page's links first, then search the web by title and author, since a program page is rarely updated with the slides. Offer only what you confirmed is the same talk or work, not another one by the same person on the same theme.
   - When you find one, do not switch on your own. Ask once whether to use it instead of the given URL, and wait for the answer before writing anything. For each candidate give its URL, what it is, and how much of it you can read (a recording without a transcript may yield only its title), and say which you recommend.
   - When you find none, go on with the given URL, and say in the report where you looked.

   The source chosen here is the one the rest of these steps read, title the page after, and put in `resource`.
2. Check how much you got. Slide hosts such as Speaker Deck often yield only the title and abstract. Write from what you could read, note in the report what you could not, and do not fill the gap by guessing.
3. Identify the central terms and claims. Only what the source names can become a link.
4. Search for related pages with varied wording using `scraps search "<query>" --json`.
5. Check the existing tags with `scraps tag list --json`.
6. Read the 3–8 most related pages by passing each hit's `key` back: `scraps get "<key>" --json`.
7. Split the central terms into those that have a page and those that do not. A term has a page only when that thing is the page's subject. A page about a source (an article, a talk, one entry of a report or catalog) is not the page for the term in its title, even when the title is exactly the term; read the body to tell, and link such a page only when you mean that source. Link the former and leave the latter out of this page.
8. Look up the source's title with `scraps get "<source title>" --json` to see whether a page of that name exists.

## 2. Write the page

Follow the writing rules in `learn`'s "5. Write the page" (`../learn/SKILL.md`), read as follows.

- "Write only what passed the check" reads as: write only what the source confirms.
- Link only what the source itself mentions. Like a book's notes and references, the links are the author's: they turn what the source cites into wiki pages. A connection you see yourself, such as another source that says something similar or a concept the source resembles but does not name, is a reader's interpretation, not the source's content, and stays out of the page however close it is.
- Do not use the abbreviation heading. The title is the source's own title, neither translated nor shortened.
- "Do not copy specification details, procedures, or exhaustive usage examples" applies as is. The reason here is not that it would summarize the source (the gist of a digest page is a summary) but that it is explanation without a connection.

The page has this form:

```
---
description: <What the source says, in one short sentence>
resource: <URL>
verified:
  - by: <you, as an agent>
    at: <now>
---

#[[Tag]] #[[Tag]]

<Gist: who says what, and where. One or two sentences.>

- <A bullet that links an existing page the source mentions. Zero to three.>
```

The `description` is what `scraps search` matches besides the key, tags, headings and link aliases, since it does not read the rest of the body. Write one short, plain sentence, in the language of the page, that tells a reader whether to open it: the main point only, in about 15 words of English or 60 characters of Japanese. Of the source's own terms that the title lacks, work in only the one or two a reader would actually search by; it is a summary, not a list of keywords, and the details belong in the gist and bullets. It holds nothing the source does not say, and no `[[links]]`. Quote the value when it contains `: ` or ` #`, which YAML would otherwise misread.

The `verified` entry says you checked the summary against the source, and nothing about the user: `by` is you as an agent, written `<producer>/<version>` (for example `claude-code/<model id>`), never a `human:` actor, and `at` is the current time (`date -u +%Y-%m-%dT%H:%M:%SZ`). It leaves the page `machine-confirmed`, which is what tells a digested page from one the user understood, and it is the date `verify` counts from when the source is revised later.

The page is a summary of the source and stands for it, so the source's URL goes in the frontmatter `resource`, not in the body. Other pages that cite the source point at this page by path in their `sources`.

Place the page without a context folder by default, and add one only when step 1 found a page with the same title. Project instructions may add local conventions for source pages, such as a category link or the context folder to use; follow them.

## 3. Verify and report

1. Reread the page and confirm no explanation without a link remains, and that the source mentions everything each link points at.
2. Confirm every tag is an existing tag.
3. Run `scraps get "<key>" --json description,verified` and confirm the description is the sentence you wrote and the tier is `machine-confirmed`. A value of the wrong shape is dropped without a warning, so only this shows it was read.
4. Run `scraps lint --rule broken-link`.
5. Read the diff and confirm nothing changed except the one new file.
6. Report separately: the page created with its tags and links, the source used when it is not the given URL, the decisions you made by rule, what could not be fetched from the source, the reason for a context folder if one was used, and warnings unrelated to this change.
