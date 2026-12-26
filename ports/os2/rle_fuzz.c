/* SPDX-License-Identifier: MIT */
#include "rle.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
static Grid grid, before;
static unsigned rng=0x12345678U;
static unsigned next(void) { rng=rng*1664525U+1013904223U; return rng; }
int main(void) {
    FILE *f;
    unsigned i,j,n,accepted=0,rejected=0;
    const char tokens[]="0123456789bo$!XY \n";
    f=fopen("fuzz.rle","w"); assert(f);
    fputs("x=512,y=512,rule=B3/S23\n512o511$o!",f); assert(!fclose(f));
    assert(import_rle(&grid,"fuzz.rle") && grid.w==512 && grid.h==512 && grid.pop==513);
    for (i=0;i<5000;++i) {
        before=grid;
        f=fopen("fuzz.rle","w"); assert(f);
        fprintf(f,"x=%u,y=%u\n",1+next()%32,1+next()%32);
        n=1+next()%80;
        for(j=0;j<n;++j) fputc(tokens[(next()>>16)%(sizeof(tokens)-1)],f);
        fputc('!',f);
        assert(!fclose(f));
        if(import_rle(&grid,"fuzz.rle")) {
            ++accepted;
            assert(grid.w>=32 && grid.w<=512 && grid.h==grid.w);
            assert(grid.pop<=(unsigned long)grid.w*grid.h);
            for(j=0;j<grid.w*grid.h;++j) assert(grid.cells[j]<=1);
        } else {
            ++rejected;
            assert(!memcmp(&grid,&before,sizeof(grid)));
        }
    }
    remove("fuzz.rle");
    printf("RLE edge/fuzz: 512x512 fixture and 5000 inputs passed (%u accepted, %u rejected).\n",accepted,rejected);
    return 0;
}
