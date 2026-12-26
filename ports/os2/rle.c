/* SPDX-License-Identifier: MIT */
#include "rle.h"
#include <stdio.h>
#include <string.h>
#include <ctype.h>
#include <stdlib.h>
static Grid incoming;
static int digits(const char **p, unsigned *mask) {
    unsigned m = 0;
    while (**p >= '0' && **p <= '8') {
        m |= 1U << (**p - '0');
        ++*p;
    }
    *mask = m;
    return 1;
}
int parse_bs(const char *s, unsigned *birth, unsigned *survive) {
    unsigned b, v;
    while (isspace((unsigned char)*s)) ++s;
    if (*s == 'B' || *s == 'b') {
        ++s; digits(&s, &b);
        if (*s++ != '/') return 0;
        if (*s != 'S' && *s != 's') return 0;
        ++s; digits(&s, &v);
    } else {
        digits(&s, &v);
        if (*s++ != '/') return 0;
        digits(&s, &b);
    }
    while (isspace((unsigned char)*s)) ++s;
    if (*s) return 0;
    *birth = b; *survive = v;
    return 1;
}
void format_bs(char *s, unsigned birth, unsigned survive) {
    unsigned i;
    *s++ = 'B';
    for (i=0; i<=8; ++i) if (birth & (1U<<i)) *s++ = (char)('0'+i);
    *s++ = '/'; *s++ = 'S';
    for (i=0; i<=8; ++i) if (survive & (1U<<i)) *s++ = (char)('0'+i);
    *s = 0;
}
static char *skip(char *p) {
    while (isspace((unsigned char)*p)) ++p;
    return p;
}
static int field(char **p, char name, unsigned *value) {
    unsigned n = 0;
    char *s = skip(*p);
    if (*s != name) return 0;
    s = skip(s+1);
    if (*s != '=') return 0;
    s = skip(s+1);
    if (!isdigit((unsigned char)*s)) return 0;
    while (isdigit((unsigned char)*s)) {
        n = n*10 + (unsigned)(*s++-'0');
        if (n > MAX_SIDE) return 0;
    }
    if (!n) return 0;
    *p = skip(s); *value = n; return 1;
}
int import_rle(Grid *g, const char *path) {
    FILE *f;
    char line[512], *p;
    unsigned w,h,b=8,v=12,side,x=0,y=0,n=0,k,ox,oy;
    int c, done=0, ok=0, has_count=0;
    f = fopen(path,"r");
    if (!f) return 0;
    do {
        if (!fgets(line,sizeof(line),f) || (!strchr(line,'\n') && !feof(f))) goto end;
        p=skip(line);
    } while (*p=='#' || !*p);
    if (!field(&p,'x',&w) || *p++!=',' || !field(&p,'y',&h)) goto end;
    if (*p) {
        if (*p++!=',') goto end;
        p=skip(p);
        if (strncmp(p,"rule",4)) goto end;
        p=skip(p+4);
        if (*p++!='=' || !parse_bs(p,&b,&v)) goto end;
    }
    side=32;
    while (side<w || side<h) side*=2;
    reset(&incoming,(b==8 && v==12)?LIFE:CUSTOM,side,side);
    incoming.birth=b; incoming.survive=v;
    ox=(side-w)/2; oy=(side-h)/2;
    while ((c=fgetc(f))!=EOF) {
        if (isspace((unsigned char)c)) continue;
        if (done) goto end;
        if (c>='0' && c<='9') {
            n=n*10+(unsigned)(c-'0'); has_count=1;
            if (n>MAX_SIDE) goto end;
            continue;
        }
        if (has_count && !n) goto end;
        k=has_count?n:1;
        if (c=='!') { if (has_count) goto end; done=1; }
        else if (c=='$') { if (y>=h || k>=h-y) goto end; y+=k; x=0; }
        else if (c=='b' || c=='o') {
            if (y>=h || x>w || k>w-x) goto end;
            if (c=='o') memset(incoming.cells+(oy+y)*side+ox+x,1,k);
            x+=k;
        } else goto end;
        n=0; has_count=0;
    }
    if (done && !ferror(f)) { recount(&incoming); *g=incoming; ok=1; }
end:
    fclose(f);
    return ok;
}
