#!/usr/bin/env bash
# Usage: REPO=<owner/name> release-pr.sh <commit> <notes-file>
# Prints tag=v<version> and writes the notes when <commit> merged a release PR
# that is not published yet. Prints nothing for any other commit.
set -euo pipefail

commit=$1 notes=$2
version=$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')
tag="v${version}"

pr=$(gh api "repos/${REPO}/commits/${commit}/pulls" |
  jq -c --arg tag "$tag" 'map(select(.title == $tag and .merged_at != null and .base.ref == "main")) | first // empty')
if [ -z "$pr" ]; then
  echo "::notice::${commit} did not merge a PR titled ${tag}; nothing to publish" >&2
  exit 0
fi

existing=$(gh api "repos/${REPO}/git/matching-refs/tags/${tag}" |
  jq -r --arg ref "refs/tags/${tag}" '.[] | select(.ref == $ref) | .ref')
if [ -n "$existing" ]; then
  echo "::notice::${tag} is already tagged; nothing to publish" >&2
  exit 0
fi

jq -r '.body // ""' <<<"$pr" | tr -d '\r' |
  awk '/^<!-- release-notes:end -->$/ {on=0} on {print} /^<!-- release-notes:start -->$/ {on=1}' >"$notes"
if ! grep -q '[^[:space:]]' "$notes"; then
  echo "::error::PR #$(jq -r .number <<<"$pr") has no release notes between its release-notes markers; add them to its body and re-run this job" >&2
  exit 1
fi

echo "tag=${tag}"
