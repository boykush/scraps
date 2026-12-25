---
name: release
description: Release a new version of Scraps from start to finish. Opens the version-bump PR with categorized release notes in its body, merges it, which publishes the GitHub Release, then follows the workflows that ship the binaries, crates.io and Homebrew and move the floating v{major} / v{major}.{minor} tags. Use this whenever the user asks to release, cut, ship or publish a Scraps version (e.g. "release 3.1.0", "v3.0.1 をリリースして"), or to finish a release that stopped halfway, such as a merged release PR with no GitHub Release yet or floating tags still on the previous version.
---

# Release

Takes a version such as `3.1.0` (semver, no `v`); the tag is `v3.1.0`. If the user gave none, propose one from what is shipping (step 1): a breaking change means major, a feature means minor, anything else patch. Confirm it before going on.

Merging the release PR is the release. Everything after it runs in GitHub Actions, so a session needs no right to publish a Release or push a tag, and a cloud session can finish one:

- `main` takes changes only through a PR that passes the checks and has the approval its rulesets require, so the version bump travels as a release PR.
- `.github/workflows/publish-release.yml` publishes the GitHub Release for a merged PR titled `v<version>`, with the notes its body carries.
- That starts `.github/workflows/release.yml`. It uploads the binaries, publishes both crates to crates.io, updates `boykush/homebrew-tap` and moves the floating tags. None of the first three can be taken back.

Get the user's go-ahead before merging, on the notes as a whole and knowing that the merge publishes. In between, keep going without stopping, and draft the release notes yourself.

A release can stop halfway, for example when a PR is waiting on checks or a session ends. Check what already exists before starting, and resume from the first step that hasn't happened:

```bash
git fetch origin main --tags --force
gh pr list --head release/v<version> --state all --json number,state,mergeCommit
gh release view v<version>
git ls-remote origin refs/tags/v<version> refs/tags/v<major> refs/tags/v<major>.<minor>
```

Without `--force`, git refuses to update a tag it already has, so the fetch fails once the floating tags have moved. The floating tags are done when they point where `v<version>` does.

## 1. See what is shipping

```bash
prev=$(git tag --list 'v[0-9]*.[0-9]*.[0-9]*' --merged origin/main --sort=-v:refname | grep -v -e - | grep -vx 'v<version>' | head -1)
gh api repos/boykush/scraps/releases/generate-notes -f tag_name=v<version> -f target_commitish=main -f previous_tag_name="${prev:?no previous tag found}" --jq .body
```

The tag pattern skips the floating `v3` / `v3.0` tags, and `grep -v -e -` skips pre-releases. Keep the `-e`: Claude Code's shell wraps `grep` with ugrep, which finds no pattern in `grep -v -- -` and leaves `$prev` empty. The `:?` stops the call when `$prev` is empty, because GitHub would guess the previous tag rather than fail. If it stops, find out why before going on: don't call `generate-notes` without a previous tag.

`generate-notes` returns every PR merged since `$prev`, whether it was merged or squashed (Renovate's are squashed), and only formats text: it creates nothing. Read the PRs that matter with `gh pr view <N> --json title,body`. A `!` in the title or `BREAKING CHANGE` in the body marks a breaking change.

## 2. Open the release PR

Branch from `origin/main` in the current checkout:

```bash
git status --porcelain                 # must print nothing
git switch -c release/v<version> origin/main
```

If the checkout has uncommitted changes, stop and ask. Don't `git stash`: every worktree of this repository shares the stash stack. Don't `git checkout main` either: it fails while another worktree has `main` checked out.

Bump the version in three places, then build so that `Cargo.lock` picks up both `scraps` and `scraps_libs`:

- `Cargo.toml`: `version` under `[workspace.package]` and under `[workspace.dependencies.scraps_libs]`
- `modules/libs/Cargo.toml`: `version`
- `mise run cargo:build`

The diff should touch those two manifests and `Cargo.lock`, nothing else. Commit it with the message `v<version>` and push it with `git push -u origin release/v<version>`. Then open the PR with `gh pr create --base main --title "v<version>"`. The title has to be exactly that: it is what makes the merge publish. Start the body with "Version bump for v<version>.", then give the release notes between two markers, each alone on its line:

```markdown
<!-- release-notes:start -->
## What's Changed
...
<!-- release-notes:end -->
```

What is between them becomes the Release as written. The rest of the body, a footer included, stays in the PR.

Write the notes in the shape of earlier releases; `gh release view v3.0.0` is a good one to match.

- If there is a breaking change, the notes open with `## ⚠️ Breaking change`: what changed, how to keep the old behaviour, and why. Leave the section out otherwise.
- `## What's Changed` has one line per PR, `<PR title> (#N)`, filed by the title's prefix. Show only the sections that have entries.

  | Prefix | Section |
  | --- | --- |
  | `feat` | ✨ Features |
  | `fix` | 🐛 Bug Fixes |
  | `perf` | ⚡ Performance |
  | `docs` | 📚 Documentation |
  | `refactor` | 🔧 Refactoring |
  | `test` | ✅ Tests |
  | anything else, and the release PR itself | 🔧 Maintenance |

- Under a feature, a fix users would notice, or a performance change, add a short paragraph from the PR body. Say what a user will notice, with numbers for performance. Routine maintenance stays on one line, and dependency updates can share one.
- End with `**Full Changelog**: https://github.com/boykush/scraps/compare/<prev>...v<version>`.

Write the body to a file outside the repository and pass it with `--body-file`, which keeps backticks and `$` away from the shell. Once the PR has a number, add its own line to the notes with `gh pr edit <number> --body-file <file>`.

## 3. Merge it

1. `gh pr checks <number> --watch --required` waits for the checks the rulesets on `main` require.
2. The approval comes from ai-review. Its `ai-review / review` check reviews the PR against the rules in boykush/adr and submits the verdict as a `claude[bot]` review: an approval when nothing is violated, a request for changes otherwise. The check isn't required, so the first command doesn't wait for it:

   ```bash
   gh run list --workflow=ai-review.yml --branch release/v<version> --limit 1 --json databaseId,status
   gh run watch <run-id> --exit-status
   gh pr view <number> --json reviewDecision
   ```

   If the run fails, or the decision is `CHANGES_REQUESTED` or `REVIEW_REQUIRED`, look at the run and the review, and tell the user. Don't look for another way to approve. The owner can bypass the approval, but that is for the user to do: never run `gh pr merge --admin`.
3. Run `generate-notes` again: PRs merged while the release PR was open ship too. Add them to the notes in the PR body.
4. With all of that in place, show the user the notes and ask whether to merge, saying that the merge publishes to GitHub, crates.io and Homebrew.
5. On a yes, run `gh pr merge <number> --merge`. A merge commit keeps the release as one commit on `main`, and the tag goes on it.

## 4. Check that it published

```bash
gh run list --workflow=publish-release.yml --limit 1 --json databaseId,headSha,status
gh run watch <run-id> --exit-status
gh release view v<version>
```

The run tags the release PR's merge commit. A pre-release version (`-rc.N`) is published as a pre-release, and the release workflow then only builds binaries.

If the run fails because the PR has no notes between its markers, add them to the PR body and re-run it. If the run says there was nothing to publish, check the PR's title. To publish by hand instead, with the notes in a file and `$sha` the merge commit of the PR:

```bash
gh release create v<version> --target "$sha" --title "v<version>" --notes-file <file>
```

## 5. Follow the release workflow

```bash
gh run list --workflow=release.yml --limit 3 --json databaseId,headBranch,status
gh run watch <run-id> --exit-status
```

Use the run whose `headBranch` is `v<version>`. `Build` uploads the five binaries. `Update homebrew formula`, `Publish to crates.io` and `Move floating tags` each start after `Build`. Any of them can fail alone and leave the release half-published, so report every job.

When one fails, show `gh run view <run-id> --log-failed` and let the user decide. Re-running is not always safe. `cargo publish` rejects a version that is already on crates.io, so a re-run fails after `scraps_libs` has gone out.

## 6. Check the floating tags

Skip this for a pre-release. Users of the setup action pin `boykush/scraps@v<major>` or `@v<major>.<minor>`, and the action installs the binaries of the version its ref carries. `Move floating tags` points both at the release commit, and leaves a tag alone when a newer release holds it:

```bash
git ls-remote origin refs/tags/v<version> refs/tags/v<major> refs/tags/v<major>.<minor>
```

The job fails when a workflow change was merged between the release PR and the job: GitHub refuses `GITHUB_TOKEN` a tag on a commit whose `.github/workflows/` differs from the default branch. Re-running doesn't help. The tags then have to be moved from a checkout with the user's own credentials, which a cloud session doesn't have: there, give the user the command below instead.

Show the user both tags' current commits and `$sha`, the release commit. On a yes, move both in one atomic push. Each lease is the commit its tag points at now, or empty for a tag that doesn't exist yet, so nothing moves if either tag changed after you looked:

```bash
git push --atomic \
  --force-with-lease=refs/tags/v<major>:<current commit> \
  --force-with-lease=refs/tags/v<major>.<minor>:<current commit, or empty> \
  origin "${sha}:refs/tags/v<major>" "${sha}:refs/tags/v<major>.<minor>"
git fetch origin --tags --force
```

Keep the braces in `${sha}`: zsh reads the `:r` after a bare `$sha` as a modifier and mangles the refspec.

## 7. Hand off

Give the user the release URL. Then suggest the `doc-update` skill to check the docs against what shipped.
