// Regenerate from a Nerd Font with named Font Logos glyphs (see README).
#include <ft2build.h>
#include FT_FREETYPE_H
#include FT_OUTLINE_H
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { N = 128 };
static unsigned char mask[N*N];
static int inside(int x, int y) {
    return mask[y*N+x] >= 128;
}

// Distances in quarter pixels, biased by 128. Negative inside.
static void write_field(FILE *out, int expand) {
    int edge[N*N], count = 0;
    for (int i = N; i < N*N-N; ++i) {
        int x = i%N, y = i/N;
        if (!x || x == N-1) continue;
        int s = inside(x,y);
        if (s != inside(x-1,y) || s != inside(x+1,y) ||
            s != inside(x,y-1) || s != inside(x,y+1))
            edge[count++] = i;
    }
    if (!count) exit(1);
    for (int i = 0; i < N*N; ++i) {
        int best = 32*32;
        for (int j = 0; j < count; ++j) {
            int dx = i%N-edge[j]%N, dy = i/N-edge[j]/N;
            int d = dx*dx+dy*dy;
            if (d < best) best = d;
        }
        double dist = best ? sqrt(best)+0.4 : fabs(mask[i]/255.0-0.5);
        int q = lround(fmin(127-expand, 4*dist));
        if (putc(128 - expand + (mask[i]>=128 ? -q : q),out)==EOF) exit(1);
    }
}

int main(int argc, char **argv) {
    // Accept a raw 128x128 alpha mask for custom vector outlines.
    if (argc == 2 && strcmp(argv[1], "--mask") == 0) {
        if (fread(mask, 1, sizeof mask, stdin) != sizeof mask) return 1;
        write_field(stdout, 1);
        return fflush(stdout) == EOF;
    }
    FT_Library lib;
    FT_Face face;
    if (argc != 2 || FT_Init_FreeType(&lib) || FT_New_Face(lib,argv[1],0,&face))
        return 1;
    char name[64], path[100];
    while (scanf("%63s",name)==1) {
        FT_UInt id = FT_Get_Name_Index(face,name);
        if (!id || FT_Load_Glyph(face,id,FT_LOAD_NO_SCALE)) {
            fprintf(stderr,"Missing %s\n",name);
            return 1;
        }
        FT_Outline *o = &face->glyph->outline;
        FT_BBox box;
        FT_Outline_Get_CBox(o,&box);
        double cx=(box.xMax+box.xMin)/2., cy=(box.yMax+box.yMin)/2.;
        double r=0;
        for(int i=0;i<o->n_points;i++)
            r=fmax(r,hypot(o->points[i].x-cx,o->points[i].y-cy));
        for(int i=0;i<o->n_points;i++) {
            FT_Vector *p=&o->points[i];
            p->x=lround(64*(N/2+58*(p->x-cx)/r));
            p->y=lround(64*(N/2+58*(p->y-cy)/r));
        }
        for(int i=0;i<N*N;i++) mask[i]=0;
        FT_Bitmap bitmap = {.rows=N,.width=N,.pitch=N,.buffer=mask,
                            .num_grays=256,.pixel_mode=FT_PIXEL_MODE_GRAY};
        if (FT_Outline_Get_Bitmap(lib,o,&bitmap)) return 1;
        snprintf(path,sizeof path,"target/fields/%s.sdf",name);
        FILE *out=fopen(path,"wb");
        if (!out) return 1;
        // Keep fine outlines visible at terminal resolution.
        write_field(out, strcmp(name,"linux-openbsd")==0 ? 5 : 1);
        if (fclose(out)) return 1;
    }
    FT_Done_Face(face);
    FT_Done_FreeType(lib);
}
