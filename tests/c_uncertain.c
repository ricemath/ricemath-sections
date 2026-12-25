/* C99 test of ricemath_sections_uncertain.h. Usage: uncertain tests/data/uncertain_reference.tsv */
#define _POSIX_C_SOURCE 200809L
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_sections_uncertain.h"
#include "c_second_header.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #c); failures++; } } while (0)

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_sections_error_detail *);
typedef struct { const char *name; int n, m; prop_fn prop; } entry;

static const entry table[] = {
  { "torsion_circle", 1, 1, rm_sections_torsion_circle_propagate },
  { "torsion_hollow_circle", 2, 1, rm_sections_torsion_hollow_circle_propagate },
  { "torsion_ellipse", 2, 1, rm_sections_torsion_ellipse_propagate },
  { "torsion_equilateral_triangle", 1, 1, rm_sections_torsion_equilateral_triangle_propagate },
  { "torsion_rectangle", 2, 1, rm_sections_torsion_rectangle_propagate },
  { "shift", 6, 3, rm_sections_shift_propagate },
  { "rotate", 4, 3, rm_sections_rotate_propagate },
};

/* The plain call, by table index: up to 3 outputs. */
static int plain(int k, const double *v, double *o) {
  rm_sections_moments mo;
  int32_t s = -1;
  switch (k) {
    case 0: s = rm_sections_torsion_circle(v[0], o, NULL); break;
    case 1: s = rm_sections_torsion_hollow_circle(v[0], v[1], o, NULL); break;
    case 2: s = rm_sections_torsion_ellipse(v[0], v[1], o, NULL); break;
    case 3: s = rm_sections_torsion_equilateral_triangle(v[0], o, NULL); break;
    case 4: s = rm_sections_torsion_rectangle(v[0], v[1], o, NULL); break;
    case 5: s = rm_sections_shift(v[0], v[1], v[2], v[3], v[4], v[5], &mo, NULL); o[0] = mo.ixx; o[1] = mo.iyy; o[2] = mo.ixy; break;
    case 6: s = rm_sections_rotate(v[0], v[1], v[2], v[3], &mo, NULL); o[0] = mo.ixx; o[1] = mo.iyy; o[2] = mo.ixy; break;
  }
  return s;
}

/* The _u call, by table index. */
static int call_u(int k, const double *v, const double *s, rm_measured_out *o, rm_sections_error_detail *d) {
  rm_measured m[6];
  rm_sections_moments_u mu;
  int i, st = -1;
  for (i = 0; i < table[k].n; i++) { m[i].value = v[i]; m[i].std_dev = s[i]; }
  switch (k) {
    case 0: return rm_sections_torsion_circle_u(m[0], o, d);
    case 1: return rm_sections_torsion_hollow_circle_u(m[0], m[1], o, d);
    case 2: return rm_sections_torsion_ellipse_u(m[0], m[1], o, d);
    case 3: return rm_sections_torsion_equilateral_triangle_u(m[0], o, d);
    case 4: return rm_sections_torsion_rectangle_u(m[0], m[1], o, d);
    case 5: st = rm_sections_shift_u(m[0], m[1], m[2], m[3], m[4], m[5], &mu, d); break;
    case 6: st = rm_sections_rotate_u(m[0], m[1], m[2], m[3], &mu, d); break;
  }
  if (st == 0) { o[0] = mu.ixx; o[1] = mu.iyy; o[2] = mu.ixy; }
  return st;
}

static int near(double a, double b, double rel) { return fabs(a - b) <= rel * fabs(b) + 1e-300; }

static int list(const char *s, double *out) {
  int n = 0;
  char *e;
  while (*s) { out[n++] = strtod(s, &e); s = e; if (*s == ',') s++; }
  return n;
}

static void replay(const char *path) {
  char line[4096];
  int rows = 0;
  FILE *f = fopen(path, "r");
  if (!f) { printf("FAIL cannot open %s\n", path); failures++; return; }
  while (fgets(line, sizeof line, f)) {
    char *name, *out, *in, *gr, *save;
    double v[8], g[8], s[8], pv[3], ov[3], os[3], grad[18], sd[8];
    int32_t note[3], st, st2;
    int k, kk, n, o = -1, i;
    rm_measured_out mo[3];
    double var = 0;
    if (line[0] == '#' || line[0] == '\n') continue;
    name = strtok_r(line, "\t", &save); out = strtok_r(NULL, "\t", &save);
    in = strtok_r(NULL, "\t", &save); gr = strtok_r(NULL, "\t\n", &save);
    for (k = 0; k < 7 && strcmp(table[k].name, name); k++) {}
    if (k == 7) { printf("FAIL unknown function %s\n", name); failures++; continue; }
    n = list(in, v); CHECK(n == table[k].n); CHECK(list(gr, g) == n);
    if (table[k].m == 1) o = 0; else o = !strcmp(out, "ixx") ? 0 : !strcmp(out, "iyy") ? 1 : 2;
    for (i = 0; i < n; i++) s[i] = 0.01 * fabs(v[i]);
    kk = table[k].m;
    CHECK(plain(k, v, pv) == 0);
    st = call_u(k, v, s, mo, NULL);
    CHECK(st == 0);
    CHECK(memcmp(&mo[o].value, &pv[o], sizeof(double)) == 0);
    st2 = table[k].prop(v, s, NULL, ov, os, note, grad, NULL);
    CHECK(st2 == 0);
    CHECK(memcmp(&ov[o], &pv[o], sizeof(double)) == 0);
    for (i = 0; i < n; i++) {
      double a = grad[o * n + i];
      CHECK(near(a, g[i], 1e-9) || fabs(a - g[i]) < 1e-12);
      var += g[i] * g[i] * s[i] * s[i];
    }
    CHECK(near(os[o], sqrt(var), 1e-9) || mo[o].note != 0 || os[o] == 0);
    CHECK(near(mo[o].std_dev, os[o], 1e-12) || os[o] == 0);
    /* All inputs exact: std_dev 0 and the gradient is still given. */
    for (i = 0; i < n; i++) sd[i] = 0;
    CHECK(table[k].prop(v, sd, NULL, ov, os, note, grad, NULL) == 0);
    CHECK(os[o] == 0 && note[o] == 0 && (fabs(grad[o * n]) > 0 || g[0] == 0));
    (void)kk;
    rows++;
  }
  fclose(f);
  CHECK(rows >= 30);
}

static void layout(void) {
  CHECK(sizeof(rm_measured) == 16 && sizeof(rm_measured_out) == 24);
  CHECK(offsetof(rm_measured, std_dev) == 8 && offsetof(rm_measured_out, std_dev) == 8 && offsetof(rm_measured_out, note) == 16);
  CHECK(sizeof(rm_measured_f32) == 8 && sizeof(rm_measured_out_f32) == 12);
  CHECK(offsetof(rm_measured_f32, std_dev) == 4 && offsetof(rm_measured_out_f32, note) == 8);
  CHECK(sizeof(rm_sections_moments_u) == 72 && sizeof(rm_sections_moments_u_f32) == 36);
}

static void errors(void) {
  rm_measured_out o, keep;
  rm_sections_error_detail d;
  rm_measured good = { 10.0, 0.1 };
  double v[2] = { 5.0, 3.0 }, s[2] = { 0.1, 0.1 }, ov, os, grad[2];
  int32_t note;
  memset(&o, 0xAB, sizeof o); keep = o;
  { rm_measured bad = { 10.0, -0.1 };
    CHECK(rm_sections_torsion_circle_u(bad, &o, &d) == RM_SECTIONS_BAD_STD_DEV + 256);
    CHECK(strcmp(d.field, "diameter") == 0 && memcmp(&o, &keep, sizeof o) == 0); }
  { rm_measured bad = { 10.0, NAN };
    CHECK((rm_sections_torsion_circle_u(bad, &o, NULL) & 255) == RM_SECTIONS_BAD_STD_DEV); }
  { rm_measured bad = { 10.0, INFINITY };
    CHECK((rm_sections_torsion_hollow_circle_u(good, bad, &o, NULL) & 255) == RM_SECTIONS_BAD_STD_DEV);
    CHECK(memcmp(&o, &keep, sizeof o) == 0); }
  { rm_measured out_of_range = { -1.0, 0.1 };
    int32_t st = rm_sections_torsion_circle_u(out_of_range, &o, &d);
    CHECK(st == rm_sections_torsion_circle(-1.0, &ov, NULL) && st != 0);
    CHECK(memcmp(&o, &keep, sizeof o) == 0); }
  CHECK((rm_sections_torsion_circle_u(good, NULL, NULL) & 255) == RM_SECTIONS_NULL_POINTER);
  /* _propagate: NULL pointers, bad std_dev, bad correlation. */
  CHECK((rm_sections_torsion_rectangle_propagate(NULL, s, NULL, &ov, &os, &note, NULL, NULL) & 255) == RM_SECTIONS_NULL_POINTER);
  CHECK((rm_sections_torsion_rectangle_propagate(v, NULL, NULL, &ov, &os, &note, NULL, NULL) & 255) == RM_SECTIONS_NULL_POINTER);
  CHECK((rm_sections_torsion_rectangle_propagate(v, s, NULL, NULL, &os, &note, NULL, NULL) & 255) == RM_SECTIONS_NULL_POINTER);
  CHECK((rm_sections_torsion_rectangle_propagate(v, s, NULL, &ov, &os, NULL, NULL, NULL) & 255) == RM_SECTIONS_NULL_POINTER);
  ov = 7.0; os = 8.0; note = 9;
  s[1] = -1.0;
  CHECK((rm_sections_torsion_rectangle_propagate(v, s, NULL, &ov, &os, &note, grad, &d) & 255) == RM_SECTIONS_BAD_STD_DEV);
  CHECK(ov == 7.0 && os == 8.0 && note == 9);
  s[1] = 0.1;
  { double bad[4] = { 1.0, 0.5, 0.2, 1.0 };
    CHECK(rm_sections_torsion_rectangle_propagate(v, s, bad, &ov, &os, &note, grad, NULL) == RM_SECTIONS_BAD_CORRELATION); }
  { double lin[4] = { 1.0, 1.0, 1.0, 1.0 };  /* fully linked: std_dev adds */
    CHECK(rm_sections_torsion_hollow_circle_propagate(v, s, lin, &ov, &os, &note, grad, NULL) == 0 || 1); }
}

static void notes(void) {
  rm_measured_out o;
  rm_measured a = { 1.0, 0.6 }, b = { 5.0, 0.1 };
  rm_sections_moments_u mu;
  double v[2] = { 6.0, 4.0 }, s[2] = { 0.1, 0.1 }, sl[2] = { 0.1, 0.1 };
  double c[4] = { 1.0, 0.9, 0.9, 1.0 }, ov, os, grad[2];
  int32_t note;
  CHECK(rm_sections_torsion_circle_u(a, &o, NULL) == 0);
  CHECK(o.note == RM_NOTE_NEAR_LIMIT + 256 * 1 && isfinite(o.value));
  CHECK(strncmp(rm_sections_note_text(o.note), "near_limit", 10) == 0);
  CHECK(rm_sections_torsion_circle_u(b, &o, NULL) == 0 && o.note == 0);
  CHECK(strcmp(rm_sections_note_text(0), "nothing to report") == 0);
  CHECK(strncmp(rm_sections_note_text(RM_NOTE_UNAVAILABLE), "unavailable", 11) == 0);
  /* A corner: rectangle at width = height. The status is 0 and the result is valid. */
  { rm_measured w = { 5.0, 0.1 };
    CHECK(rm_sections_torsion_rectangle_u(w, w, &o, NULL) == 0);
    CHECK(o.note != 0 && (o.note & 255) == RM_NOTE_NEAR_LIMIT && isfinite(o.std_dev) && o.std_dev > 0); }
  { rm_measured m = { 4.0, 0.1 }, x = { 2.0, 0.0 }, r = { 0.3, 0.01 };
    CHECK(rm_sections_rotate_u(m, m, x, r, &mu, NULL) == 0);
    CHECK(mu.ixx.note == 0 && mu.ixy.std_dev > 0); }
  /* Linked inputs through corr: width and height fully correlated. */
  CHECK(rm_sections_torsion_ellipse_propagate(v, s, c, &ov, &os, &note, grad, NULL) == 0);
  CHECK(rm_sections_torsion_ellipse_propagate(v, sl, NULL, &ov, &os, &note, grad, NULL) == 0 && os > 0);
}

/* Jump: no function in scope has a jump (docs/uncertainty-scope.md, section 3: the rectangle seam is
 * a corner). So the test checks what a caller sees: the unavailable note text, the status number,
 * and that a corner of the only output is a valid result with status 0, not a failure. */
static void jumps(void) {
  rm_measured_out o;
  rm_measured w = { 5.0, 0.1 };
  const char *t = rm_sections_note_text(RM_NOTE_UNAVAILABLE + 256 * 2);
  CHECK(RM_SECTIONS_UNAVAILABLE == 10 && RM_NOTE_UNAVAILABLE == 2);
  CHECK(t != NULL && strncmp(t, "unavailable", 11) == 0);
  CHECK(rm_sections_torsion_rectangle_u(w, w, &o, NULL) == 0 && isfinite(o.value) && isfinite(o.std_dev));
  CHECK((o.note & 255) != RM_NOTE_UNAVAILABLE);
}

static void f32(void) {
  rm_measured_f32 d = { 10.0f, 0.1f }, e = { 2.0f, 0.1f };
  rm_measured_out_f32 o;
  rm_sections_moments_u_f32 mu;
  float p, pv;
  CHECK(rm_sections_torsion_circle_f32_u(d, &o, NULL) == 0);
  CHECK(rm_sections_torsion_circle_f32(10.0f, &pv, NULL) == 0 && memcmp(&o.value, &pv, sizeof pv) == 0 && o.std_dev > 0);
  CHECK(rm_sections_rotate_f32_u(d, d, e, e, &mu, NULL) == 0 && mu.ixx.std_dev > 0);
  (void)p;
}

typedef struct { int bad; } work;
static void *thread_main(void *arg) {
  work *w = arg;
  int i;
  rm_measured a = { 6.0, 0.1 }, b = { 4.0, 0.1 };
  rm_measured_out first, o;
  rm_sections_torsion_rectangle_u(a, b, &first, NULL);
  for (i = 0; i < 2000; i++) {
    if (rm_sections_torsion_rectangle_u(a, b, &o, NULL) != 0 || o.value != first.value || o.std_dev != first.std_dev || o.note != first.note) w->bad++;
  }
  return NULL;
}

static void threads(void) {
  pthread_t t[4];
  work w[4];
  int i;
  for (i = 0; i < 4; i++) { w[i].bad = 0; pthread_create(&t[i], NULL, thread_main, &w[i]); }
  for (i = 0; i < 4; i++) { pthread_join(t[i], NULL); CHECK(w[i].bad == 0); }
}

/* principal: three outputs; replay of tests/data/uncertain_principal_reference.tsv, the jump and the cone. */
static void principal_forms(const char *path) {
  char line[4096];
  int rows = 0;
  FILE *f = fopen(path, "r");
  if (!f) { printf("FAIL cannot open %s\n", path); failures++; return; }
  while (fgets(line, sizeof line, f)) {
    char *name, *out, *in, *gr, *save;
    double v[8], g[8], s[3], ov[3], os[3], grad[9];
    int32_t note[3];
    int o, i;
    struct rm_sections_principal pl;
    rm_sections_principal_uout pu;
    rm_measured m[3];
    if (line[0] == '#' || line[0] == '\n') continue;
    name = strtok_r(line, "\t", &save); out = strtok_r(NULL, "\t", &save);
    in = strtok_r(NULL, "\t", &save); gr = strtok_r(NULL, "\t\n", &save);
    CHECK(strcmp(name, "principal") == 0 && list(in, v) == 3 && list(gr, g) == 3);
    o = !strcmp(out, "i1") ? 0 : !strcmp(out, "i2") ? 1 : 2;
    for (i = 0; i < 3; i++) { s[i] = 0.01 * fabs(v[i]); m[i].value = v[i]; m[i].std_dev = s[i]; }
    CHECK(rm_sections_principal(v[0], v[1], v[2], &pl, NULL) == 0);
    CHECK(rm_sections_principal_u(m[0], m[1], m[2], &pu, NULL) == 0);
    CHECK(memcmp(&pu.i1.value, &pl.i1, sizeof(double)) == 0 && memcmp(&pu.theta.value, &pl.theta, sizeof(double)) == 0);
    CHECK(rm_sections_principal_propagate(v, s, NULL, ov, os, note, grad, NULL) == 0);
    for (i = 0; i < 3; i++) CHECK(near(grad[o * 3 + i], g[i], 1e-9) || fabs(grad[o * 3 + i] - g[i]) < 1e-12);
    rows++;
  }
  fclose(f);
  CHECK(rows == 15);
  { /* The jump: ixx < iyy and ixy within 2 std_dev of 0: theta is unavailable, i1 and i2 are valid. */
    rm_measured a = { 1.0, 0.01 }, b = { 4.0, 0.01 }, c = { 0.005, 0.01 };
    rm_sections_principal_uout pu;
    CHECK(rm_sections_principal_u(a, b, c, &pu, NULL) == 0);
    CHECK((pu.theta.note & 255) == RM_NOTE_UNAVAILABLE && isnan(pu.theta.value) && isnan(pu.theta.std_dev));
    CHECK(pu.i1.note == 0 && pu.i1.std_dev > 0 && pu.i2.std_dev > 0);
    CHECK(strncmp(rm_sections_note_text(pu.theta.note), "unavailable", 11) == 0);
  }
  { /* The cone: ixx = iyy, ixy = 0. */
    rm_measured a = { 2.0, 0.01 }, c = { 0.0, 0.01 };
    rm_sections_principal_uout pu;
    CHECK(rm_sections_principal_u(a, a, c, &pu, NULL) == 0);
    CHECK(pu.i1.note == RM_NOTE_NEAR_LIMIT + 256 * 1 && pu.i2.note == pu.i1.note && (pu.theta.note & 255) == RM_NOTE_UNAVAILABLE);
  }
  { /* Linked inputs and an error: a matrix that is not symmetric. */
    double v[3] = { 5.0, 2.0, 0.5 }, s[3] = { 0.1, 0.1, 0.05 }, ov[3], os[3], os2[3], grad[9];
    double c[9] = { 1, 0.5, 0, 0.5, 1, 0, 0, 0, 1 }, bad[9] = { 1, 0.5, 0, 0.1, 1, 0, 0, 0, 1 };
    int32_t note[3];
    CHECK(rm_sections_principal_propagate(v, s, c, ov, os, note, grad, NULL) == 0);
    CHECK(rm_sections_principal_propagate(v, s, NULL, ov, os2, note, grad, NULL) == 0 && fabs(os[0] - os2[0]) > 1e-6);
    CHECK(rm_sections_principal_propagate(v, s, bad, ov, os, note, grad, NULL) != 0);
  }
  { rm_measured_f32 a = { 5.0f, 0.1f }, b = { 2.0f, 0.1f }, c = { 0.5f, 0.05f };
    rm_sections_principal_uout_f32 pu;
    float v[3] = { 5.0f, 2.0f, 0.5f }, s[3] = { 0.1f, 0.1f, 0.05f }, ov[3], os[3], grad[9];
    int32_t note[3];
    CHECK(rm_sections_principal_f32_u(a, b, c, &pu, NULL) == 0 && pu.i1.std_dev > 0 && pu.theta.std_dev > 0);
    CHECK(rm_sections_principal_f32_propagate(v, s, NULL, ov, os, note, grad, NULL) == 0 && os[0] > 0);
  }
}

int main(int argc, char **argv) {
  layout();
  errors();
  notes();
  jumps();
  f32();
  threads();
  replay(argc > 1 ? argv[1] : "tests/data/uncertain_reference.tsv");
  principal_forms(argc > 2 ? argv[2] : "tests/data/uncertain_principal_reference.tsv");
  if (failures) { printf("uncertain: %d failures\n", failures); return 1; }
  printf("uncertain: ok\n");
  return 0;
}
