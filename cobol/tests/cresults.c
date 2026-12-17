/* Results of the C library for the functions that have no fixture rows
 * (transforms and finite elements), in the R record form of replay.cob. */
#include "ricemath_sections.h"

#include <stdio.h>
#include <string.h>

static void bits(const double *v, size_t n)
{
    size_t i;
    if (n == 0) {
        printf("-");
    }
    for (i = 0; i < n; i++) {
        uint64_t u;
        memcpy(&u, &v[i], sizeof u);
        printf("%s%016llx", i ? "," : "", (unsigned long long)u);
    }
}

static int rows;

static void row(const char *kind, const char *item, const double *args, size_t nargs,
                int32_t code, const double *out, size_t nout,
                const rm_sections_error_detail *detail)
{
    printf("R\t%s\t%s\tc%d\t", kind, item, ++rows);
    bits(args, nargs);
    printf("\t%d\t", (int)rm_sections_error_kind(code));
    bits(out, code == 0 ? nout : 0);
    printf("\t%s\n", code == 0 ? "-" : detail->field);
}

static void transforms(double bad)
{
    const double a[6] = {bad, 50.0, 7.0, 12.0, 2.0, 3.0};
    const double r[4] = {bad, 50.0, 7.0, 0.5};
    float f[6], rf[4];
    rm_sections_error_detail d;
    rm_sections_moments m;
    rm_sections_moments_f32 mf;
    struct rm_sections_principal p;
    struct rm_sections_principal_f32 pf;
    double out[3], fa[6], ra[4];
    int32_t code;
    int i;

    for (i = 0; i < 6; i++) {
        f[i] = (float)a[i];
        fa[i] = (double)f[i];
    }
    for (i = 0; i < 4; i++) {
        rf[i] = (float)r[i];
        ra[i] = (double)rf[i];
    }
    code = rm_sections_shift(a[0], a[1], a[2], a[3], a[4], a[5], &m, &d);
    if (code == 0) { out[0] = m.ixx; out[1] = m.iyy; out[2] = m.ixy; }
    row("f64", "shift", a, 6, code, out, 3, &d);
    code = rm_sections_shift_f32(f[0], f[1], f[2], f[3], f[4], f[5], &mf, &d);
    if (code == 0) { out[0] = (double)mf.ixx; out[1] = (double)mf.iyy; out[2] = (double)mf.ixy; }
    row("f32", "shift", fa, 6, code, out, 3, &d);
    code = rm_sections_rotate(r[0], r[1], r[2], r[3], &m, &d);
    if (code == 0) { out[0] = m.ixx; out[1] = m.iyy; out[2] = m.ixy; }
    row("f64", "rotate", r, 4, code, out, 3, &d);
    code = rm_sections_rotate_f32(rf[0], rf[1], rf[2], rf[3], &mf, &d);
    if (code == 0) { out[0] = (double)mf.ixx; out[1] = (double)mf.iyy; out[2] = (double)mf.ixy; }
    row("f32", "rotate", ra, 4, code, out, 3, &d);
    code = rm_sections_principal(r[0], r[1], r[2], &p, &d);
    if (code == 0) { out[0] = p.i1; out[1] = p.i2; out[2] = p.theta; }
    row("f64", "principal", r, 3, code, out, 3, &d);
    code = rm_sections_principal_f32(rf[0], rf[1], rf[2], &pf, &d);
    if (code == 0) { out[0] = (double)pf.i1; out[1] = (double)pf.i2; out[2] = (double)pf.theta; }
    row("f32", "principal", ra, 3, code, out, 3, &d);
}

/* A 2 by 1 rectangle of four triangles around its centre. Arguments of a
 * record: node count, nodes, triangle indices, then Poisson's ratio. */
#define NODES 5
#define TRIS 4
#define NARGS (1 + 2 * NODES + 3 * TRIS)

static void fem(double width)
{
    const size_t tri[3 * TRIS] = {0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4};
    const double nodes[2 * NODES] = {0.0, 0.0, width, 0.0, width, 1.0, 0.0, 1.0, width / 2.0, 0.5};
    float nf[2 * NODES];
    double a[NARGS + 1], af[NARGS + 1], out[4];
    const float nu = 0.25f;
    rm_sections_error_detail d;
    rm_sections_shear_areas s;
    rm_sections_shear_areas_f32 sf;
    float one, two[2];
    int32_t code;
    int i;

    a[0] = af[0] = NODES;
    for (i = 0; i < 2 * NODES; i++) {
        nf[i] = (float)nodes[i];
        a[1 + i] = nodes[i];
        af[1 + i] = (double)nf[i];
    }
    for (i = 0; i < 3 * TRIS; i++) {
        a[1 + 2 * NODES + i] = af[1 + 2 * NODES + i] = (double)tri[i];
    }
    a[NARGS] = 0.25;
    af[NARGS] = (double)nu;

    code = rm_sections_fem_torsion_constant(nodes, NODES, tri, TRIS, out, &d);
    row("f64", "fem_torsion_constant", a, NARGS, code, out, 1, &d);
    code = rm_sections_fem_torsion_constant_f32(nf, NODES, tri, TRIS, &one, &d);
    if (code == 0) { out[0] = (double)one; }
    row("f32", "fem_torsion_constant", af, NARGS, code, out, 1, &d);
    code = rm_sections_fem_warping_constant(nodes, NODES, tri, TRIS, out, &d);
    row("f64", "fem_warping_constant", a, NARGS, code, out, 1, &d);
    code = rm_sections_fem_warping_constant_f32(nf, NODES, tri, TRIS, &one, &d);
    if (code == 0) { out[0] = (double)one; }
    row("f32", "fem_warping_constant", af, NARGS, code, out, 1, &d);
    code = rm_sections_fem_shear_centre(nodes, NODES, tri, TRIS, out, &d);
    row("f64", "fem_shear_centre", a, NARGS, code, out, 2, &d);
    code = rm_sections_fem_shear_centre_f32(nf, NODES, tri, TRIS, two, &d);
    if (code == 0) { out[0] = (double)two[0]; out[1] = (double)two[1]; }
    row("f32", "fem_shear_centre", af, NARGS, code, out, 2, &d);
    code = rm_sections_fem_shear_areas_pilkey(nodes, NODES, tri, TRIS, 0.25, &s, &d);
    if (code == 0) { out[0] = s.asy; out[1] = s.asz; out[2] = s.ky; out[3] = s.kz; }
    row("f64", "fem_shear_areas_pilkey", a, NARGS + 1, code, out, 4, &d);
    code = rm_sections_fem_shear_areas_pilkey_f32(nf, NODES, tri, TRIS, nu, &sf, &d);
    if (code == 0) { out[0] = (double)sf.asy; out[1] = (double)sf.asz; out[2] = (double)sf.ky; out[3] = (double)sf.kz; }
    row("f32", "fem_shear_areas_pilkey", af, NARGS + 1, code, out, 4, &d);
    code = rm_sections_fem_shear_areas_cowper(nodes, NODES, tri, TRIS, 0.25, &s, &d);
    if (code == 0) { out[0] = s.asy; out[1] = s.asz; out[2] = s.ky; out[3] = s.kz; }
    row("f64", "fem_shear_areas_cowper", a, NARGS + 1, code, out, 4, &d);
    code = rm_sections_fem_shear_areas_cowper_f32(nf, NODES, tri, TRIS, nu, &sf, &d);
    if (code == 0) { out[0] = (double)sf.asy; out[1] = (double)sf.asz; out[2] = (double)sf.ky; out[3] = (double)sf.kz; }
    row("f32", "fem_shear_areas_cowper", af, NARGS + 1, code, out, 4, &d);
}

int main(int argc, char **argv)
{
    /* With an argument, print the records of the other input file too. */
    if (argc > 1) {
        FILE *in = fopen(argv[1], "r");
        static char line[70000];
        if (in == NULL) {
            return 1;
        }
        while (fgets(line, sizeof line, in) != NULL) {
            if (strncmp(line, "END ", 4) == 0) {
                if (sscanf(line + 4, "%d", &rows) != 1) {
                    return 1;
                }
            } else {
                fputs(line, stdout);
            }
        }
        fclose(in);
    }
    transforms(100.0);
    transforms(1.0 / 0.0);
    fem(2.0);
    fem(0.0);
    printf("END %d\n", rows);
    return 0;
}
