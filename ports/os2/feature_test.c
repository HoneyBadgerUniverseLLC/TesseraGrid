/* SPDX-License-Identifier: MIT */
#include "rle.h"
#include "analysis.h"
#include "history.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>
static Grid g, old;
static History h;
static Cycle c;
static void fixture(const char *text) {
    FILE *f=fopen("pattern.rle","w"); assert(f); fputs(text,f); assert(!fclose(f));
}
int main(void) {
    unsigned b,v,i;
    char rule[24];
    Metrics m;
    assert(parse_bs("B36/S23",&b,&v) && b==72 && v==12);
    assert(parse_bs("23/36",&b,&v) && b==72 && v==12);
    assert(!parse_bs("B9/S23",&b,&v));
    assert(!parse_bs("B3/S23junk",&b,&v));
    format_bs(rule,72,12); assert(!strcmp(rule,"B36/S23"));
    fixture("#N Glider\nx = 3, y = 3, rule = B3/S23\nbo$2bo$3o!\n");
    assert(import_rle(&g,"pattern.rle") && g.mode==LIFE && g.pop==5 && g.w==32);
    assert(g.cells[14*32+15] && g.cells[15*32+16]);
    fixture("x=2,y=2,rule=B36/S23\n2o$2o!\n");
    assert(import_rle(&g,"pattern.rle") && g.mode==CUSTOM && g.birth==72 && g.pop==4);
    old=g;
    fixture("x=2,y=2\n3o!"); assert(!import_rle(&g,"pattern.rle"));
    assert(!memcmp(&g,&old,sizeof(g)));
    fixture("x=513,y=2\no!"); assert(!import_rle(&g,"pattern.rle"));
    fixture("x=2,y=2\n0o!"); assert(!import_rle(&g,"pattern.rle"));
    fixture("x=2,y=2\no"); assert(!import_rle(&g,"pattern.rle"));
    fixture("x=2,y=2\no!o"); assert(!import_rle(&g,"pattern.rle"));
    measure(&g,&m); assert(m.population==4 && m.counts[0]==1020 && m.entropy>0);
    assert(history_push(&h,&g)); cycle_begin(&c,&g);
    step(&g); assert(history_push(&h,&g)); assert(cycle_observe(&c,&g)==1);
    assert(history_move(&h,&g,-1) && g.gen==0);
    assert(history_move(&h,&g,1) && g.gen==1);
    for(i=0;i<105;++i) {step(&g); assert(history_push(&h,&g));}
    assert(h.count==HISTORY_LIMIT && h.pos==HISTORY_LIMIT-1);
    assert(history_move(&h,&g,-1)); step(&g); assert(history_push(&h,&g));
    assert(!history_move(&h,&g,1));
    history_clear(&h); remove("pattern.rle");
    puts("RLE, rule validation, analysis, history and cycle fixtures passed.");
    return 0;
}
