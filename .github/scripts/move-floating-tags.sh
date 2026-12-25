#!/usr/bin/env bash
# Usage: REPO=<owner/name> move-floating-tags.sh <v-tag> <commit>
# Points v<major> and v<major>.<minor> at <commit>, except where a newer
# release already holds the tag. DRY_RUN=1 only prints what would move.
set -euo pipefail

tag=$1 commit=$2
if ! [[ $tag =~ ^(v[0-9]+)\.([0-9]+)\.[0-9]+$ ]]; then
  echo "::error::${tag} is not a v<major>.<minor>.<patch> tag" >&2
  exit 1
fi
major=${BASH_REMATCH[1]} minor="${BASH_REMATCH[1]}.${BASH_REMATCH[2]}"
refs=$(gh api --paginate "repos/${REPO}/git/matching-refs/tags/${major}" --jq '.[].ref')

for floating in "$minor" "$major"; do
  newest=$(sed -n "s|^refs/tags/||p" <<<"$refs" |
    grep -E "^${floating//./\\.}(\.[0-9]+)+$" | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | sort -V | tail -1)
  if [ "$newest" != "$tag" ]; then
    echo "::notice::${floating} stays: ${newest} is newer than ${tag}"
    continue
  fi
  echo "${floating} -> ${commit}"
  [ "${DRY_RUN:-}" != 1 ] || continue
  if grep -qx "refs/tags/${floating}" <<<"$refs"; then
    gh api -X PATCH "repos/${REPO}/git/refs/tags/${floating}" -f sha="$commit" -F force=true --silent
  else
    gh api "repos/${REPO}/git/refs" -f ref="refs/tags/${floating}" -f sha="$commit" --silent
  fi
done
