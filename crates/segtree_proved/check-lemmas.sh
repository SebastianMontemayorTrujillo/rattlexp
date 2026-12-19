#!/bin/bash
# Checks specs/ and proofs/Span.antt with AnTT alone, on any machine where AnTT builds
# (an Apple-silicon Mac works). Build it first: (cd upstream/antt && cargo build --release -p antt)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
antt="$here/../../upstream/antt"
work="$(mktemp -d)"
mkdir -p "$work/src"
cp "$here/specs/Lib.antt" "$work/src/Specs.antt"
sed 's/Rattle\.segtree_proved\.specs/check.Specs/' "$here/proofs/Span.antt" > "$work/src/Span.antt"
printf 'pub mod Specs\npub mod Span\n' > "$work/src/Lib.antt"
printf '{"name": "check", "mounts": {"std": "%s/lib", "native": "%s/lib/native"}, "native-extensions": ["nat"]}\n' \
    "$antt" "$antt" > "$work/antt-project.json"
cd "$work" && "$antt/target/release/antt" check src
