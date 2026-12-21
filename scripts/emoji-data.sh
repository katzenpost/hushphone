#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
#
# Writes src/emoji.txt, the emoji picker's list, from Unicode's emoji-test.txt: the
# fully-qualified emoji in the order keyboards show them, by group, with their CLDR short names.
# The skin-tone components are left out; the toned emoji themselves stay.
#
#   scripts/emoji-data.sh [version]   (default 15.0)
#
# 15.0 is the newest version that the emoji fonts of Android 14, Debian 12 and Ubuntu 24.04 all
# draw, so the picker offers nothing that shows as a box there.
set -eu

version=${1:-15.0}
out=$(dirname "$0")/../src/emoji.txt
tmp=$(mktemp)
licence=$(mktemp)
trap 'rm -f "$tmp" "$licence"' EXIT

curl -fsSL "https://unicode.org/Public/emoji/$version/emoji-test.txt" -o "$tmp"
curl -fsSL https://www.unicode.org/license.txt -o "$licence"

{
	cat <<EOF
# The emoji picker's list: Emoji $version, from Unicode's emoji-test.txt,
# https://unicode.org/Public/emoji/$version/emoji-test.txt, made by scripts/emoji-data.sh.
# The fully-qualified emoji in the order keyboards show them; "@" starts a group.
# Each line: the code points, in hex; then the CLDR short name.
#
EOF
	sed 's/^/# /; s/ $//' "$licence"
	awk '
		/^# group: / {
			group = substr($0, 10)
			if (group != "Component") print "@" group
			next
		}
		group == "Component" || /^#/ || !/; fully-qualified/ { next }
		{
			split($0, parts, ";")
			cps = parts[1]
			sub(/ +$/, "", cps)
			# "# 😀 E1.0 grinning face": the name follows the emoji and its version.
			name = $0
			sub(/^[^#]*# [^ ]+ E[0-9.]+ /, "", name)
			print cps ";" name
		}
	' "$tmp"
} > "$out"

echo "wrote $out: $(grep -vc '^[#@]' "$out") emoji"
