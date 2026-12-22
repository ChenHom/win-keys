#!/bin/sh
set -eu
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -f "$work/poc" "$work/"*.rs "$work/spaces.rs.source"; rmdir "$work"' EXIT
cp poc.rs "$work/"
cp ../../../src/hotkeys.rs ../../../src/macos/selection.rs "$work/"
cp ../../../src/macos/spaces.rs "$work/spaces.rs.source"
cd "$work"
sed -e "s/Option<Instant>/Option<Duration>/;s/{Bounds, Screens}/Screens/" -e 's/use std::time::{Duration, Instant};/use super::{Duration, Instant};/' -e '/^unsafe extern "C" {/,/^}/c\
use super::{win_keys_begin_step, win_keys_end_step, win_keys_step_safe};
' spaces.rs.source > spaces.rs
rustc --edition=2024 poc.rs -o poc
./poc
