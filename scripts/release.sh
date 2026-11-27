#!/usr/bin/env bash
# Build, sign, archive and publish a DoctKey version to public GitHub Releases.
# Re-runnable: if the release already exists but lacks the ZIP, attach it; if
# the ZIP is already attached, do nothing.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="${VERSION:-}"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "error: VERSION must use semantic version format (for example 0.2.1)" >&2
  exit 2
fi
if ! command -v gh >/dev/null 2>&1; then
  echo "error: GitHub CLI (gh) is required to publish releases" >&2
  exit 1
fi
if ! git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "error: this source folder is not a Git repository" >&2
  exit 1
fi
if [[ -n "$(git -C "$ROOT" status --porcelain)" ]]; then
  echo "error: commit all source changes before publishing a release" >&2
  exit 1
fi

SIGN_ID="${SIGN_ID:-}"
if [[ -z "$SIGN_ID" ]]; then
  SIGN_ID="$(security find-identity -v -p codesigning 2>/dev/null \
    | grep -oE '"(Apple Development|Developer ID Application): [^"]*"' \
    | head -1 | tr -d '"' || true)"
fi
if [[ -z "$SIGN_ID" ]]; then
  echo "error: an Apple Development or Developer ID signing identity is required" >&2
  exit 1
fi

REPOSITORY="OneTwoTen/doct-mac-key"
TAG="v$VERSION"
APP="$ROOT/build/DoctKey.app"
ARCHIVE="$ROOT/build/DoctKey-$VERSION-macos-arm64.zip"

ASSET_NAME="$(basename "$ARCHIVE")"

# An existing release is fine as long as it carries the package the updater
# looks for. If the package is missing (e.g. the release was created from the
# GitHub UI), reuse the release and attach the freshly built ZIP instead of
# failing. If the package is already there, the command is a no-op.
RELEASE_EXISTS=0
if gh release view "$TAG" --repo "$REPOSITORY" >/dev/null 2>&1; then
  RELEASE_EXISTS=1
  EXISTING_ASSETS="$(gh release view "$TAG" --repo "$REPOSITORY" \
    --json assets --jq '.assets[].name' 2>/dev/null || true)"
  if grep -Fxq "$ASSET_NAME" <<<"$EXISTING_ASSETS"; then
    echo "==> $TAG already ships $ASSET_NAME; nothing to publish"
    echo "Published: https://github.com/$REPOSITORY/releases/tag/$TAG"
    exit 0
  fi
  echo "==> release $TAG exists but has no $ASSET_NAME; building and attaching the package"
fi

echo "==> building DoctKey $VERSION"
DOCTKEY_VERSION="$VERSION" DOCTKEY_BUILD_NUMBER="$VERSION" "$ROOT/scripts/build.sh"

echo "==> signing with $SIGN_ID"
codesign --force --deep --options runtime --sign "$SIGN_ID" "$APP"
codesign --verify --deep --strict "$APP"

echo "==> creating $ARCHIVE"
rm -f "$ARCHIVE"
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ARCHIVE"

if [[ "$RELEASE_EXISTS" -eq 1 ]]; then
  echo "==> uploading $ASSET_NAME to existing $TAG"
  gh release upload "$TAG" "$ARCHIVE" --repo "$REPOSITORY"
else
  echo "==> publishing $TAG to $REPOSITORY"
  gh release create "$TAG" "$ARCHIVE" \
    --repo "$REPOSITORY" \
    --title "DoctKey $VERSION" \
    --notes "DoctKey Vietnamese input method for macOS. This release is published outside the Apple App Store."
fi

echo "==> verifying the published package"
PUBLISHED_ASSETS="$(gh release view "$TAG" --repo "$REPOSITORY" \
  --json assets --jq '.assets[].name' 2>/dev/null || true)"
if ! grep -Fxq "$ASSET_NAME" <<<"$PUBLISHED_ASSETS"; then
  echo "error: $TAG does not contain $ASSET_NAME; installed DoctKey builds cannot update from it" >&2
  echo "hint: attach the package with: gh release upload $TAG $ARCHIVE --repo $REPOSITORY" >&2
  exit 1
fi

echo "Published: https://github.com/$REPOSITORY/releases/tag/$TAG"
