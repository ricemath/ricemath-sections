/*
 * ricemath_sections_uncertain.h: optional functions for numbers with an uncertainty.
 *
 * Include this header only when you want an uncertainty. It includes the plain header,
 * which does not change; a program without uncertainty never sees these names.
 *
 * _u form: one rm_measured (value, std_dev) for each real input, in the order of the plain
 * function. The output is an rm_measured_out (or a struct with one for each field).
 * The value of the output has the same bits as the plain result.
 * std_dev 0 is an exact input. The unit of std_dev is the unit of its input.
 *
 * ALWAYS READ note OF EACH OUTPUT. Status 0 does not mean that note is 0.
 *   note 0: nothing to report.
 *   note = kind + 256 * (input position + 1):
 *     kind 1, near_limit: the result is valid; the input at that position (counted from 1)
 *       is within 2 standard deviations of its limit, or a formula seam is that near.
 *     kind 2, unavailable: value and std_dev are NaN; the other outputs are normal.
 *   rm_sections_note_text(note) gives a static text.
 * An error gives a status other than 0 and writes nothing to the outputs.
 *
 * _propagate form: the same function with arrays, for linked inputs and other languages.
 *   value, std_dev: one element for each input. corr: n x n row-major, or NULL (independent).
 *   out_value, out_std_dev, out_note: one element for each output.
 *   out_grad: outputs x inputs, row-major, or NULL. It holds the partial derivative of every
 *   input, also of an exact input (std_dev 0).
 *   Output variance = sum over i, j of g[i] g[j] u[i] u[j] r[i][j].
 *
 * The layout of the structs below is frozen: rm_measured is 2 doubles, rm_measured_out is
 * 2 doubles and an int32_t (the f32 forms: 2 floats, and 2 floats and an int32_t).
 * Every ricemath library defines the same types under the same guards.
 */
#ifndef RICEMATH_SECTIONS_UNCERTAIN_H
#define RICEMATH_SECTIONS_UNCERTAIN_H
#include "ricemath_sections.h"

#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif

#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif

#define RM_SECTIONS_BAD_STD_DEV 8
#define RM_SECTIONS_BAD_CORRELATION 9
#define RM_SECTIONS_UNAVAILABLE 10
#define RM_NOTE_NEAR_LIMIT 1
#define RM_NOTE_UNAVAILABLE 2

typedef struct rm_sections_moments_u { rm_measured_out ixx, iyy, ixy; } rm_sections_moments_u;
typedef struct rm_sections_moments_u_f32 { rm_measured_out_f32 ixx, iyy, ixy; } rm_sections_moments_u_f32;
typedef struct rm_sections_principal_uout { rm_measured_out i1, i2, theta; } rm_sections_principal_uout;
typedef struct rm_sections_principal_uout_f32 { rm_measured_out_f32 i1, i2, theta; } rm_sections_principal_uout_f32;

#ifdef __cplusplus
extern "C" {
#endif

const char *rm_sections_note_text(int32_t note);

int32_t rm_sections_torsion_circle_u(rm_measured diameter, rm_measured_out *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_circle_f32_u(rm_measured_f32 diameter, rm_measured_out_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_u(rm_measured diameter, rm_measured thickness, rm_measured_out *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_f32_u(rm_measured_f32 diameter, rm_measured_f32 thickness, rm_measured_out_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_u(rm_measured width, rm_measured height, rm_measured_out *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_f32_u(rm_measured_f32 width, rm_measured_f32 height, rm_measured_out_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_u(rm_measured side, rm_measured_out *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_f32_u(rm_measured_f32 side, rm_measured_out_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_u(rm_measured width, rm_measured height, rm_measured_out *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_f32_u(rm_measured_f32 width, rm_measured_f32 height, rm_measured_out_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_u(rm_measured ixx, rm_measured iyy, rm_measured ixy, rm_measured area, rm_measured dx, rm_measured dy, rm_sections_moments_u *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_f32_u(rm_measured_f32 ixx, rm_measured_f32 iyy, rm_measured_f32 ixy, rm_measured_f32 area, rm_measured_f32 dx, rm_measured_f32 dy, rm_sections_moments_u_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_u(rm_measured ixx, rm_measured iyy, rm_measured ixy, rm_measured angle, rm_sections_moments_u *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_f32_u(rm_measured_f32 ixx, rm_measured_f32 iyy, rm_measured_f32 ixy, rm_measured_f32 angle, rm_sections_moments_u_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_principal_u(rm_measured ixx, rm_measured iyy, rm_measured ixy, rm_sections_principal_uout *out, rm_sections_error_detail *detail);
int32_t rm_sections_principal_f32_u(rm_measured_f32 ixx, rm_measured_f32 iyy, rm_measured_f32 ixy, rm_sections_principal_uout_f32 *out, rm_sections_error_detail *detail);

/* Lower-level forms. Inputs, then outputs: 1 output (3 for shift, rotate and principal). */
int32_t rm_sections_torsion_circle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_circle_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_shift_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_shift_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_principal_propagate(const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, int32_t *out_note, double *out_grad, rm_sections_error_detail *detail);
int32_t rm_sections_principal_f32_propagate(const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, int32_t *out_note, float *out_grad, rm_sections_error_detail *detail);

#ifdef __cplusplus
}
#endif
#endif
