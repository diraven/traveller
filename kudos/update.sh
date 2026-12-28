#!/bin/sh
# Copies the card's files from the kudos repository at a commit.
set -eu
commit=${1:?Usage: kudos/update.sh <commit>}
cd "$(dirname "$0")"
for file in card.js i18n.js logo.js; do
	curl -fsS "https://raw.githubusercontent.com/diraven/kudos/$commit/src/$file" -o "$file.new"
done
for file in card.js i18n.js logo.js; do mv "$file.new" "$file"; done
sed -i.old "s/at commit \`[0-9a-f]*\`/at commit \`$commit\`/" README.md && rm README.md.old
