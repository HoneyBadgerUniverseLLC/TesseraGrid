#!/bin/sh
set -eu
cd "$(dirname "$0")"
src="$PWD"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
cd "$tmp"
if [ "$(uname -s)" = Linux ]; then export ASAN_OPTIONS=detect_leaks=1; fi
export UBSAN_OPTIONS=halt_on_error=1
cc=${CC:-cc}
flags="-std=c99 -Wall -Wextra -Werror -g -fsanitize=address,undefined -fno-omit-frame-pointer"
$cc $flags "$src/classic.c" "$src/analysis.c" "$src/history.c" "$src/classic_test.c" -lm -o classic-test
$cc $flags "$src/classic.c" "$src/analysis.c" "$src/history.c" "$src/rle.c" "$src/feature_test.c" -lm -o feature-test
$cc $flags "$src/classic.c" "$src/rle.c" "$src/rle_fuzz.c" -lm -o rle-fuzz
./classic-test
./feature-test
./rle-fuzz
