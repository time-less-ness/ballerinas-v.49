#!/bin/sh
# Picks the language seed of the naming zones (data/LanguageModule/_Zones.json), for languages in the order you like
# them: the region of the core and 2 of the 8 large regions round it have the first, 2 the second, 1 each the others.
# At most 30 seconds.
#   sh devtools/language_seed.sh English French Italian German Spanish
# A new seed changes the names of all stars, clouds and regions (not where they are).
set -eu
cd "$(dirname "$0")/.."
cargo build --release -q -p ballerinas-tools
exec target/release/ballerinas language-seed "$@"
