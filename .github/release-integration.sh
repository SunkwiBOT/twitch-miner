#!/usr/bin/env bash
# Publishes the Home Assistant integration to its own repository when its code changed since the
# last release there. Run from the release workflow, at the root of the released tag, against a
# checkout of that repository with its tags; `gh` finds it in GH_REPO.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: release-integration.sh <integration-checkout> <version>" >&2
  exit 1
fi

target="$1"
version="$2"
last="$(git -C "$target" for-each-ref --count=1 --sort=-v:refname --format='%(refname:short)' 'refs/tags/v*')"

rm -rf "${target:?}/custom_components"
cp -R custom_components hacs.json LICENSE "$target/"
git -C "$target" add -A

if [ -n "$last" ]; then
  # ! The version alone is not a change: every release of the miner writes its own into the manifest.
  changes="$(git -C "$target" diff --cached -I '^  "version": ' "$last" -- custom_components hacs.json)"

  if [ -z "$changes" ]; then
    echo "::notice::the Home Assistant integration has not changed since $last, nothing to publish"
    exit 0
  fi
fi

# ! Nothing to commit when a run failed between the push and the release: only the release is left.
if ! git -C "$target" diff --cached --quiet; then
  git -C "$target" config user.name "github-actions[bot]"
  git -C "$target" config user.email "github-actions[bot]@users.noreply.github.com"
  git -C "$target" commit --quiet -m "chore(release): v$version"
  git -C "$target" push --quiet origin HEAD:main
fi

gh release create "v$version" --target main \
  --title "v$version - Twitch Miner for Home Assistant" \
  --notes "The integration as it comes with [Twitch Miner v$version](https://github.com/SunkwiBOT/twitch-miner/releases/tag/v$version)."
