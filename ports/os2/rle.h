/* SPDX-License-Identifier: MIT */
#ifndef TG_RLE_H
#define TG_RLE_H
#include "classic.h"
int import_rle(Grid *g, const char *path);
int parse_bs(const char *s, unsigned *birth, unsigned *survive);
void format_bs(char *s, unsigned birth, unsigned survive);
#endif
