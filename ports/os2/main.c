/* SPDX-License-Identifier: MIT */
#define INCL_WIN
#define INCL_GPI
#define INCL_DEV
#include <os2.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include "classic.h"
#include "ids.h"
#include "analysis.h"
#include "history.h"
#include "rle.h"
#include <stdlib.h>

#define TIMER_ID 1
#define STATUS_HEIGHT 25
static HAB hab;
static HWND frame;
static Grid grid;
static History history;
static Cycle cycle;
static HDC buffer_dc;
static HPS buffer_ps;
static HBITMAP buffer_bitmap;
static LONG buffer_w, buffer_h;
static BOOL running;
static ULONG delay = 160;
static LONG cell, left, bottom;
static BOOL show_chart;
static LONG footer(void) { return STATUS_HEIGHT+(show_chart?64:0); }
static const LONG colors[] = {
    0xF5F3EA, 0x517A56, 0x577D9C, 0xB78249, 0x996A95,
    0xAB5959, 0x649B93, 0xA8A15F, 0x3D5679, 0x98623D, 0x764C6F,
    0x32796D, 0xA97883, 0x80975D, 0x62718A, 0xBE925D
};

static void layout(HWND hwnd) {
    RECTL r;
    LONG cx, cy;
    WinQueryWindowRect(hwnd, &r);
    cx = (r.xRight - r.xLeft) / (LONG)grid.w;
    cy = (r.yTop - r.yBottom - footer()) / (LONG)grid.h;
    cell = cx < cy ? cx : cy;
    if (cell < 1) cell = 1;
    left = (r.xRight - (LONG)grid.w * cell) / 2;
    bottom = footer() + (r.yTop - footer() - (LONG)grid.h * cell) / 2;
}
static void fit_large_grid(void) {
    if (grid.w>=512 || grid.h>=512)
        WinSetWindowPos(frame,HWND_TOP,0,0,0,0,SWP_MAXIMIZE|SWP_ACTIVATE);
}
static void refresh(HWND hwnd) {
    char title[96];
    sprintf(title, "TesseraGrid/OS2 - %s%s", mode_names[grid.mode],
            running ? " (running)" : " (paused)");
    WinSetWindowText(frame, title);
    WinInvalidateRect(hwnd, NULL, FALSE);
}
static void stop(HWND hwnd) {
    if (running) WinStopTimer(hab, hwnd, TIMER_ID);
    running = FALSE;
}
static void toggle(HWND hwnd) {
    if (running) stop(hwnd);
    else running = WinStartTimer(hab, hwnd, TIMER_ID, delay) != 0;
}
static void message(HWND hwnd, const char *text) {
    WinMessageBox(HWND_DESKTOP, hwnd, (PSZ)text, "TesseraGrid/OS2", 0,
                  MB_OK | MB_INFORMATION | MB_MOVEABLE);
}
static void remember(HWND hwnd, BOOL changed_rule) {
    if (!history_push(&history, &grid)) {
        history_clear(&history);
        stop(hwnd);
        message(hwnd,"Not enough memory for history. Simulation paused; existing grid retained.");
    }
    if (changed_rule) cycle_begin(&cycle,&grid);
}
static void advance(HWND hwnd) {
    step(&grid);
    cycle_observe(&cycle,&grid);
    remember(hwnd,FALSE);
}
static int numeric(const char *s,unsigned min,unsigned max,unsigned *out) {
    unsigned n=0;
    if (!*s) return 0;
    for (;*s;++s) {
        if (*s<'0' || *s>'9' || n>max) return 0;
        n=n*10+(unsigned)(*s-'0');
    }
    if (n<min || n>max) return 0;
    *out=n; return 1;
}
static MRESULT EXPENTRY rules(HWND dlg, ULONG msg, MPARAM mp1, MPARAM mp2) {
    char text[32], st[32], er[32];
    unsigned b,v,n,r,i;
    SWP pos;
    switch(msg) {
    case WM_INITDLG:
        if (WinQueryWindowPos(dlg,&pos))
            WinSetWindowPos(dlg,HWND_TOP,
                (WinQuerySysValue(HWND_DESKTOP,SV_CXSCREEN)-pos.cx)/2,
                (WinQuerySysValue(HWND_DESKTOP,SV_CYSCREEN)-pos.cy)/2,0,0,SWP_MOVE);
        format_bs(text,grid.birth,grid.survive);
        WinSetDlgItemText(dlg,ID_BS,text);
        sprintf(st,"%u",grid.states); WinSetDlgItemText(dlg,ID_STATES,st);
        sprintf(er,"%u",grid.rule); WinSetDlgItemText(dlg,ID_ELEMENTARY,er);
        WinSendDlgItemMsg(dlg,ID_BS,EM_SETTEXTLIMIT,MPFROMSHORT(24),0);
        WinSendDlgItemMsg(dlg,ID_STATES,EM_SETTEXTLIMIT,MPFROMSHORT(2),0);
        WinSendDlgItemMsg(dlg,ID_ELEMENTARY,EM_SETTEXTLIMIT,MPFROMSHORT(3),0);
        return 0;
    case WM_COMMAND:
        if (SHORT1FROMMP(mp1)==DID_CANCEL) { WinDismissDlg(dlg,FALSE); return 0; }
        if (SHORT1FROMMP(mp1)==DID_OK) {
            WinQueryDlgItemText(dlg,ID_BS,sizeof(text),text);
            WinQueryDlgItemText(dlg,ID_STATES,sizeof(st),st);
            WinQueryDlgItemText(dlg,ID_ELEMENTARY,sizeof(er),er);
            if (!parse_bs(text,&b,&v) || !numeric(st,3,16,&n) ||
                !numeric(er,0,255,&r)) {
                message(dlg,"Invalid rule or state count. Use B3/S23, 3-16 states, and 0-255.");
                return 0;
            }
            if (grid.mode!=CUSTOM && grid.mode!=GENERATIONS && grid.mode!=ELEMENTARY) {
                grid.mode=CUSTOM;
                for (i=0;i<(unsigned long)grid.w*grid.h;++i) grid.cells[i]=grid.cells[i]!=0;
            }
            grid.birth=b; grid.survive=v; grid.states=n; grid.rule=r;
            if (grid.mode==GENERATIONS)
                for (i=0;i<(unsigned long)grid.w*grid.h;++i)
                    if (grid.cells[i]>=n) grid.cells[i]=0;
            recount(&grid); WinDismissDlg(dlg,TRUE); return 0;
        }
        break;
    }
    return WinDefDlgProc(dlg,msg,mp1,mp2);
}
static void metrics(HWND hwnd) {
    Metrics m;
    char text[768], rule[24], state[80], period[32], bounds[64];
    unsigned i;
    stop(hwnd);
    measure(&grid,&m);
    format_bs(rule,grid.birth,grid.survive);
    if (cycle.period) sprintf(period,"%lu",cycle.period); else strcpy(period,"Not detected");
    if (m.population) sprintf(bounds,"%u,%u to %u,%u",m.min_x,m.min_y,m.max_x,m.max_y);
    else strcpy(bounds,"Empty");
    if (grid.mode==CUSTOM || grid.mode==GENERATIONS) sprintf(state,"%s, %u states",rule,grid.mode==CUSTOM?2:grid.states);
    else if (grid.mode==ELEMENTARY) sprintf(state,"Rule %u",grid.rule);
    else strcpy(state,mode_names[grid.mode]);
    sprintf(text,"Mode: %s\r\nGeneration: %lu\r\nPopulation: %lu of %lu\r\nEntropy: %.4f bits/cell\r\nBounds: %s\r\nCycle period: %s\r\nHistory: %u of %u snapshots\r\nState counts:",
        state,grid.gen,m.population,(unsigned long)grid.w*grid.h,m.entropy,bounds,period,
        history.count?history.pos+1:0,history.count);
    for(i=0;i<=maxstate(&grid);++i) {
        char part[32];
        sprintf(part," %u:%lu",i,m.counts[i]); strcat(text,part);
        if(i%4==3) strcat(text,"\r\n");
    }
    message(hwnd,text);
}
static void session(HWND hwnd, BOOL save, BOOL rle) {
    FILEDLG dlg;
    HWND selected;
    FILE *test;
    stop(hwnd);
    memset(&dlg, 0, sizeof(dlg));
    dlg.cbSize = sizeof(dlg);
    dlg.fl = FDS_CENTER | (save ? FDS_SAVEAS_DIALOG : FDS_OPEN_DIALOG);
    strcpy(dlg.szFullFile, rle ? "*.RLE" : "*.TGC");
    selected = WinFileDlg(HWND_DESKTOP, hwnd, &dlg);
    if (selected && dlg.lReturn == DID_OK) {
        if (save) {
            test = fopen(dlg.szFullFile, "rb");
            if (test) {
                fclose(test);
                if (WinMessageBox(HWND_DESKTOP, hwnd, "Replace existing file?",
                        "Save session", 0, MB_YESNO | MB_QUERY | MB_MOVEABLE) != MBID_YES)
                    return;
            }
            if (!save_grid(&grid, dlg.szFullFile)) message(hwnd, "Unable to save session.");
        } else if (!(rle ? import_rle(&grid,dlg.szFullFile) : load_grid(&grid, dlg.szFullFile))) {
            message(hwnd, rle ? "Invalid or unsupported binary RLE pattern." : "Invalid or unreadable TesseraGrid session.");
        } else { remember(hwnd,TRUE); fit_large_grid(); }
    }
    refresh(hwnd);
}
static void release_buffer(void) {
    if (buffer_ps) {
        if (buffer_bitmap) { GpiSetBitmap(buffer_ps,NULLHANDLE); GpiDeleteBitmap(buffer_bitmap); }
        GpiDestroyPS(buffer_ps);
    }
    if (buffer_dc) DevCloseDC(buffer_dc);
    buffer_ps=0; buffer_dc=0; buffer_bitmap=0; buffer_w=buffer_h=0;
}
static HPS draw_buffer(HWND hwnd,LONG w,LONG h) {
    SIZEL size;
    BITMAPINFOHEADER2 bm;
    if (w<=0 || h<=0) return 0;
    if (buffer_bitmap && w==buffer_w && h==buffer_h) return buffer_ps;
    release_buffer();
    buffer_dc=DevOpenDC(hab,OD_MEMORY,"*",0,NULL,WinQueryWindowDC(hwnd));
    if (!buffer_dc) return 0;
    size.cx=w; size.cy=h;
    buffer_ps=GpiCreatePS(hab,buffer_dc,&size,PU_PELS|GPIT_MICRO|GPIA_ASSOC);
    if (!buffer_ps) { release_buffer(); return 0; }
    memset(&bm,0,sizeof(bm));
    bm.cbFix=sizeof(bm); bm.cx=w; bm.cy=h; bm.cPlanes=1; bm.cBitCount=24;
    buffer_bitmap=GpiCreateBitmap(buffer_ps,&bm,0,NULL,NULL);
    if (!buffer_bitmap || GpiSetBitmap(buffer_ps,buffer_bitmap)==HBM_ERROR) { release_buffer(); return 0; }
    buffer_w=w; buffer_h=h;
    return buffer_ps;
}
static void chart(HPS ps, HWND hwnd) {
    RECTL r, bg;
    POINTL pt;
    unsigned i;
    unsigned long maximum=1;
    LONG span, x;
    char caption[128];
    if (!show_chart) return;
    WinQueryWindowRect(hwnd,&r);
    if (r.xRight<100 || r.yTop<footer()+8) return;
    bg.xLeft=8; bg.xRight=r.xRight-8; bg.yBottom=STATUS_HEIGHT+2; bg.yTop=footer()-2;
    WinFillRect(ps,&bg,colors[0]);
    span=bg.xRight-bg.xLeft-12;
    for (i=0;i<history.count;++i) if (history.items[i]->pop>maximum) maximum=history.items[i]->pop;
    GpiSetColor(ps,0x23372B);
    sprintf(caption,"Population history: %u/%u snapshots, max %lu",history.count?history.pos+1:0,history.count,maximum);
    pt.x=bg.xLeft+5; pt.y=bg.yTop-14;
    GpiCharStringAt(ps,&pt,(LONG)strlen(caption),caption);
    GpiSetColor(ps,colors[1]);
    for (i=0;i<history.count;++i) {
        pt.x=bg.xLeft+6+(history.count>1?span*i/(history.count-1):0);
        pt.y=bg.yBottom+4+(LONG)(history.items[i]->pop*32UL/maximum);
        if (!i) GpiMove(ps,&pt); else GpiLine(ps,&pt);
    }
    if (history.count) {
        x=bg.xLeft+6+(history.count>1?span*history.pos/(history.count-1):0);
        GpiSetColor(ps,0xB78249);
        pt.x=x; pt.y=bg.yBottom+3; GpiMove(ps,&pt);
        pt.y=bg.yBottom+38; GpiLine(ps,&pt);
    }
}
static void paint(HWND hwnd) {
    HPS ps, target;
    RECTL r, rect;
    POINTL blt[3];
    POINTL point;
    unsigned x, y, state;
    char status[128];
    target = WinBeginPaint(hwnd, NULLHANDLE, &r);
    WinQueryWindowRect(hwnd, &rect);
    ps=draw_buffer(hwnd,rect.xRight,rect.yTop);
    if (!ps) ps=target;
    GpiCreateLogColorTable(ps, 0, LCOLF_RGB, 0, 0, NULL);
    WinFillRect(ps, &rect, 0xE6E6DC);
    layout(hwnd);
    rect.xLeft = left;
    rect.xRight = left + (LONG)grid.w * cell;
    rect.yBottom = bottom;
    rect.yTop = bottom + (LONG)grid.h * cell;
    WinFillRect(ps, &rect, colors[0]);
    for (y = 0; y < grid.h; ++y) {
        for (x = 0; x < grid.w; ++x) {
            state = grid.cells[y * grid.w + x];
            if (!state) continue;
            rect.xLeft = left + (LONG)x * cell;
            rect.xRight = rect.xLeft + cell - (cell > 4);
            rect.yBottom = bottom + (LONG)(grid.h - 1 - y) * cell;
            rect.yTop = rect.yBottom + cell - (cell > 4);
            WinFillRect(ps, &rect, colors[state]);
        }
    }
    if (grid.mode == ANT) {
        rect.xLeft = left + (LONG)grid.ax * cell;
        rect.xRight = rect.xLeft + cell;
        rect.yBottom = bottom + (LONG)(grid.h - 1 - grid.ay) * cell;
        rect.yTop = rect.yBottom + cell;
        WinFillRect(ps, &rect, 0xC04949);
    }
    WinQueryWindowRect(hwnd,&rect);
    if (rect.yTop>footer()) rect.yTop=footer();
    WinFillRect(ps,&rect,0xE6E6DC);
    chart(ps,hwnd);
    sprintf(status, "Gen: %lu   Cells: %lu   %ux%u   %s",
            grid.gen, grid.pop, grid.w, grid.h, running ? "Running" : "Paused");
    WinQueryWindowRect(hwnd,&rect);
    if ((LONG)grid.w*cell>rect.xRight || (LONG)grid.h*cell>rect.yTop-footer())
        strcat(status,"   (Maximize to view)");
    point.x = 8; point.y = 7;
    GpiSetColor(ps, 0x23372B);
    GpiCharStringAt(ps, &point, (LONG)strlen(status), status);
    if (ps!=target) {
        blt[0].x=r.xLeft; blt[0].y=r.yBottom;
        blt[1].x=r.xRight; blt[1].y=r.yTop;
        blt[2]=blt[0];
        GpiBitBlt(target,ps,3,blt,ROP_SRCCOPY,BBO_IGNORE);
    }
    WinEndPaint(target);
}
static MRESULT EXPENTRY client(HWND hwnd, ULONG msg, MPARAM mp1, MPARAM mp2) {
    unsigned id;
    LONG x, y;
    unsigned long idx;
    switch (msg) {
    case WM_PAINT:
        paint(hwnd);
        return 0;
    case WM_SIZE:
        WinInvalidateRect(hwnd, NULL, FALSE);
        return 0;
    case WM_BUTTON1DOWN:
        layout(hwnd);
        x = (LONG)SHORT1FROMMP(mp1) - left;
        y = (LONG)SHORT2FROMMP(mp1) - bottom;
        if ((LONG)SHORT2FROMMP(mp1)>=footer() && x >= 0 && y >= 0 && x < (LONG)grid.w * cell && y < (LONG)grid.h * cell) {
            stop(hwnd);
            idx = (unsigned long)(grid.h - 1 - y / cell) * grid.w + x / cell;
            grid.cells[idx] = (unsigned char)((grid.cells[idx] + 1) % (maxstate(&grid) + 1));
            recount(&grid);
            remember(hwnd,TRUE);
            refresh(hwnd);
        }
        return 0;
    case WM_TIMER:
        if (SHORT1FROMMP(mp1) == TIMER_ID && running) {
            advance(hwnd);
            WinInvalidateRect(hwnd, NULL, FALSE);
        }
        return 0;
    case WM_COMMAND:
        id = SHORT1FROMMP(mp1);
        if (id >= ID_MODE && id < ID_MODE + MODES) {
            stop(hwnd); reset(&grid, id - ID_MODE, grid.w, grid.h); pattern(&grid, 0); remember(hwnd,TRUE);
        } else if (id >= ID_PATTERN && id < ID_PATTERN + 5) {
            stop(hwnd); pattern(&grid, id - ID_PATTERN); remember(hwnd,TRUE);
        } else if (id >= ID_BOUNDARY && id < ID_BOUNDARY + 3) {
            stop(hwnd); grid.boundary = id - ID_BOUNDARY; remember(hwnd,TRUE);
        } else if (id >= ID_SIZE && id < ID_SIZE + 5) {
            unsigned n=32U<<(id-ID_SIZE), b=grid.birth, v=grid.survive, st=grid.states, er=grid.rule, bound=grid.boundary;
            stop(hwnd); reset(&grid, grid.mode, n, n);
            grid.birth=b; grid.survive=v; grid.states=st; grid.rule=er; grid.boundary=bound;
            pattern(&grid, 0); remember(hwnd,TRUE); fit_large_grid();
        } else switch (id) {
        case ID_RUN: toggle(hwnd); break;
        case ID_STEP: stop(hwnd); advance(hwnd); break;
        case ID_CLEAR: stop(hwnd); clear(&grid); remember(hwnd,TRUE); break;
        case ID_RANDOM: stop(hwnd); randomize(&grid, (unsigned long)time(NULL), 25); remember(hwnd,TRUE); break;
        case ID_OPEN: session(hwnd, FALSE, FALSE); break;
        case ID_SAVE: session(hwnd, TRUE, FALSE); break;
        case ID_IMPORT: session(hwnd,FALSE,TRUE); break;
        case ID_RULE: stop(hwnd); if (WinDlgBox(HWND_DESKTOP,hwnd,rules,NULLHANDLE,ID_DLG_RULE,NULL)==TRUE) remember(hwnd,TRUE); break;
        case ID_UNDO: stop(hwnd); if (history_move(&history,&grid,-1)) cycle_begin(&cycle,&grid); break;
        case ID_REDO: stop(hwnd); if (history_move(&history,&grid,1)) cycle_begin(&cycle,&grid); break;
        case ID_METRICS: metrics(hwnd); break;
        case ID_CHART: show_chart=!show_chart; break;
        case ID_FAST: stop(hwnd); delay = 80; break;
        case ID_SLOW: stop(hwnd); delay = 300; break;
        case ID_ABOUT:
            message(hwnd, "TesseraGrid/OS2\r\nNative 32-bit Presentation Manager edition.\r\n"
                     "MIT-licensed TesseraGrid engine.\r\nHoney Badger Universe LLC.");
            break;
        case ID_EXIT:
            WinPostMsg(hwnd, WM_CLOSE, 0, 0);
            return 0;
        }
        refresh(hwnd);
        return 0;
    case WM_CLOSE:
        stop(hwnd);
        WinPostMsg(hwnd, WM_QUIT, 0, 0);
        return 0;
    }
    return WinDefWindowProc(hwnd, msg, mp1, mp2);
}
int main(void) {
    HMQ queue;
    HWND hwnd;
    QMSG msg;
    ULONG flags = FCF_TITLEBAR | FCF_SYSMENU | FCF_SIZEBORDER | FCF_MINMAX |
                 FCF_MENU | FCF_TASKLIST | FCF_CLOSEBUTTON;
    LONG width, height;
    hab = WinInitialize(0);
    if (!hab) return 1;
    queue = WinCreateMsgQueue(hab, 0);
    if (!queue) { WinTerminate(hab); return 1; }
    reset(&grid, LIFE, 64, 64);
    pattern(&grid, 0);
    history_push(&history,&grid); cycle_begin(&cycle,&grid);
    if (!WinRegisterClass(hab, "TesseraGridOS2", client, CS_SIZEREDRAW, 0)) goto fail;
    frame = WinCreateStdWindow(HWND_DESKTOP, 0, &flags, "TesseraGridOS2",
                              "TesseraGrid/OS2", 0, NULLHANDLE, ID_MAIN, &hwnd);
    if (!frame) goto fail;
    width = WinQuerySysValue(HWND_DESKTOP, SV_CXSCREEN);
    height = WinQuerySysValue(HWND_DESKTOP, SV_CYSCREEN);
    if (width > 720) width = 720;
    if (height > 560) height = 560;
    WinSetWindowPos(frame, HWND_TOP, 8, 8, width - 32, height - 60,
                    SWP_SIZE | SWP_MOVE | SWP_SHOW | SWP_ACTIVATE);
    refresh(hwnd);
    while (WinGetMsg(hab, &msg, NULLHANDLE, 0, 0)) WinDispatchMsg(hab, &msg);
    release_buffer(); history_clear(&history);
    WinDestroyWindow(frame);
    WinDestroyMsgQueue(queue);
    WinTerminate(hab);
    return 0;
fail:
    release_buffer(); history_clear(&history);
    WinDestroyMsgQueue(queue);
    WinTerminate(hab);
    return 1;
}
