#!/usr/bin/env bash
#
# Bump the crate version and tag the release.
#
# Usage: ./scripts/bump-version.sh <major|minor|patch>
#
#   major  -> 0.2.0 becomes 1.0.0
#   minor  -> 0.2.0 becomes 0.3.0
#   patch  -> 0.2.0 becomes 0.2.1
#
# Updates the version in:
#   1. Cargo.toml            (package `version`)
#   2. README.md             (both `wwise-waapi = "..."` install snippets)
#
# Then creates a git tag named after the version with no prefix
# (e.g. version 0.2.0 is tagged `0.2.0`, not `v0.2.0`).
set -euo pipefail

usage() {
    echo "Usage: $0 <major|minor|patch>"
    exit 1
}

[[ $# -eq 1 ]] || usage

level="$1"
case "$level" in
    major | minor | patch) ;;
    *) usage ;;
esac

# Portable in-place sed: macOS BSD sed needs `-i ''`, GNU sed needs `-i`.
if sed --version >/dev/null 2>&1; then
    sed_i() { sed -i "$@"; }
else
    sed_i() { sed -i '' "$@"; }
fi

current="$(sed -n 's/^version = "\([0-9][0-9]*\.[0-9][0-9]*\.[0-9][0-9]*\)"/\1/p' Cargo.toml | head -n1)"
if [[ -z "$current" ]]; then
    echo "error: could not read package version from Cargo.toml" >&2
    exit 1
fi

IFS='.' read -r major minor patch <<<"$current"

case "$level" in
    major) major=$((major + 1)); minor=0; patch=0 ;;
    minor) minor=$((minor + 1)); patch=0 ;;
    patch) patch=$((patch + 1)) ;;
esac

new="$major.$minor.$patch"

if git rev-parse "$new" >/dev/null 2>&1; then
    echo "error: tag $new already exists" >&2
    exit 1
fi

echo "Bumping version $current -> $new"

sed_i "s/^version = \"$current\"/version = \"$new\"/" Cargo.toml
sed_i "s/wwise-waapi = \"$current\"/wwise-waapi = \"$new\"/g" README.md

git tag -a "$new" -m "wwise-waapi $new"

echo "Done. Version updated to $new and tagged as $new."
