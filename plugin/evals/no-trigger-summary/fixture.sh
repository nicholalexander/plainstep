#!/usr/bin/env bash
set -euo pipefail

cat > release-notes.md <<'DOC'
# Release 4.2

- The export job now finishes about twice as fast on large accounts.
- Administrators can set a session timeout for each team.
- Fixed: invoices with more than 500 lines no longer fail to render.
- The legacy reporting API is deprecated and will be removed in release 5.0.
DOC
