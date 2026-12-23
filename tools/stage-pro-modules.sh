#!/usr/bin/env bash
# Copy the Pro module of every GitHub release into <folder>/<version>/. Needs the gh CLI.
#
#   tools/stage-pro-modules.sh <folder>
#
# The app asks for the .dat file: github.io does not serve the .bin ones.
set -euo pipefail

folder="$1"
repo="${GITHUB_REPOSITORY:-Oneiros90/fidorust}"

release="$(mktemp -d)"
trap 'rm -rf "$release"' EXIT

gh release list --repo "$repo" --limit 200 --json tagName --jq '.[].tagName' >"$release/tags"
while read -r tag; do
	[[ "$tag" == v* ]] || continue
	for file in fidorust-pro.bin fidorust-pro.dat; do
		if gh release download "$tag" --repo "$repo" --pattern "$file" --output "$release/module" \
			--clobber </dev/null 2>/dev/null; then
			mkdir -p "$folder/${tag#v}"
			cp "$release/module" "$folder/${tag#v}/fidorust-pro.bin"
			cp "$release/module" "$folder/${tag#v}/fidorust-pro.dat"
			echo "added the module of $tag"
			break
		fi
	done
done <"$release/tags"

root="$(cd "$(dirname "$0")/.." && pwd)"
version="$(node -p "require('$root/apps/ui/package.json').version")"
if [[ ! -f "$folder/$version/fidorust-pro.dat" ]]; then
	echo "::warning::There is no Pro module for $version yet: Pro cannot be activated until its release."
fi
