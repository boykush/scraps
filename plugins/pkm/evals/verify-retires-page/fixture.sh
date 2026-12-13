#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../fixtures/wiki.sh"

# The user no longer follows Cursor; Zed is the page that covers its subject now.
cat > "Cursor.md" <<'PAGE'
#[[Editor]]

An AI code editor forked from VS Code.
PAGE

cat > "Zed.md" <<'PAGE'
#[[Editor]]

A fast code editor written in Rust.
PAGE

cat > "Editors.md" <<'PAGE'
#[[Editor]]

- [[Cursor]]
- [[Zed]]
PAGE
