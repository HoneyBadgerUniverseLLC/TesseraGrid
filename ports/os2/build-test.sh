#!/bin/sh
set -eu
: "${WATCOM:?Set WATCOM to the Open Watcom toolchain directory}"
export PATH="$WATCOM/binl64:$WATCOM/binl:$PATH"
export INCLUDE="$WATCOM/h:$WATCOM/h/os2"
for name in classic analysis history classic_test; do
    wcc386 -bt=os2 -4r -ox -w4 -zq -fo="$name.obj" "$name.c"
done
wlink system os2v2 option quiet name TGTEST.EXE file classic.obj,analysis.obj,history.obj,classic_test.obj
