#!/bin/bash
# publish-public.sh - sync canonical to the public GitHub mirror, safely.
# The ONLY supported way to publish the public mirror.
# Usage: sh scripts/publish-public.sh "commit message"

set -e
CANONICAL="$(cd "$(dirname "$0")/.." && pwd)"
MIRROR="$(dirname "$CANONICAL")/GobbleClock-public"
MESSAGE="${1:-Sync the public snapshot from canonical}"

if [ ! -d "$MIRROR/.git" ]; then
  echo "ERROR: mirror clone not found at $MIRROR" >&2
  exit 1
fi

rsync -a --delete \
  --exclude .git \
  --exclude target \
  --exclude AGENTS.md \
  --exclude SESSIONS.md \
  "$CANONICAL/" "$MIRROR/"

UNEXPECTED=$(cd "$MIRROR" && find . -type f -not -path './.git/*' \
  | grep -v -E '^\./(crates/[^/]+|\.github/[^/]+|docs/[^/]+|assets/[^/]+|scripts/[^/]+|\.gitignore|CHANGELOG\.md|CONTRIBUTING\.md|Cargo\.lock|Cargo\.toml|LICENSE|README\.md|SECURITY\.md|deny\.toml)' || true)

if [ -n "$UNEXPECTED" ]; then
  echo "ERROR: unexpected files would be published:" >&2
  echo "$UNEXPECTED" >&2
  echo "Refusing to commit. Fix the exclusion list or the allowlist deliberately." >&2
  exit 1
fi

SPACED=$(cd "$MIRROR" && find . -type f -not -path './.git/*' -name '* *' || true)
if [ -n "$SPACED" ]; then
  echo "ERROR: filenames with spaces violate the project convention:" >&2
  echo "$SPACED" >&2
  exit 1
fi

cd "$MIRROR"
if [ -z "$(git status --short)" ]; then
  echo "Mirror already up to date, nothing to publish."
  exit 0
fi

git add -A
git -c user.name="Network Optional" -c user.email="dennis@networkoptional.com" \
  commit -m "$MESSAGE"
git push origin main
echo "Published: $(git rev-parse --short HEAD)"
