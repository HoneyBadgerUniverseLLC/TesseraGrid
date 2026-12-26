#!/bin/sh
set -eu
: "${WATCOM:?Set WATCOM to the Open Watcom toolchain directory}"
export PATH="$WATCOM/binl64:$WATCOM/binl:$PATH"
export INCLUDE="$WATCOM/h:$WATCOM/h/os2"
for f in main classic analysis history rle classic_test feature_test; do
    wcc386 -bt=os2 -4r -ox -w4 -zq -fo="$f.obj" "$f.c"
done
wlink system os2v2_pm option quiet name TESSERA.EXE file main.obj,classic.obj,analysis.obj,history.obj,rle.obj
wrc -q -bt=os2 -i="$WATCOM/h/os2" tessera.rc TESSERA.EXE
wlink system os2v2 option quiet name TGTEST.EXE file classic_test.obj,classic.obj,analysis.obj,history.obj
wlink system os2v2 option quiet name TGFEAT.EXE file feature_test.obj,classic.obj,analysis.obj,history.obj,rle.obj
