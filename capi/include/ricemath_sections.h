/*
 * Status: 0 ok, 1 invalid_input, 2 too_few_vertices, 3 zero_area,
 * 4 out_of_range, 5 null_pointer, 6 panic, 7 unknown_error.
 * A calculation returning status 0 writes *out; another status leaves it unchanged.
 * A null input or output pointer returns an encoded kind 5, even when count is zero.
 * Non-null pointers must be aligned and valid for the call. Outputs must be
 * writable, disjoint from input arrays, and have no concurrent access.
 * xy and segments hold count pairs (2 * count values); parts holds count structs.
 * xy pairs are (x, y); segments pairs are (length, thickness).
 * zpx and zpy are NaN where the crate has no closed form.
 * Use one length unit: area is unit^2, moduli unit^3, moments and torsion unit^4.
 * Angles are in radians. This interface provides geometry only.
 * A code is 0 for success, otherwise kind + 256 * (position + 1).
 * Position is zero-based among ALL C arguments, including output pointers.
 * No applicable argument gives the kind alone; out_of_range always does so.
 * Null pointers give kind 5 with their argument position; panic gives 6.
 * Constructor and scalar torsion names follow their C argument order.
 * Polygon vertices aliases xy; composite item fields alias parts.
 * Other unmatched names have no position. Too few vertices and zero area
 * have no position. f32 functions use the same argument positions.
 * Decode kind with rm_sections_error_kind(code) (code & 255), kind name with
 * rm_sections_error_kind_name(code), and position with (code >> 8) - 1.
 * There is no stored error state; a code can be decoded on any thread.
 * Returned strings are static and must not be freed.
 * The error detail struct belongs to the caller.
 * Its size is 208 bytes for both f64 and f32 functions.
 * Every calculation ends with an optional detail pointer; NULL is allowed.
 * A non-null detail is written once: all zero on success, otherwise the error.
 * field is the core name (vertices, a part field, or an out_of_range result);
 * the code identifies the C argument. No error state is stored.
 * Use one aligned, writable detail per call; it must not overlap any argument.
 */
#ifndef RICEMATH_SECTIONS_H
#define RICEMATH_SECTIONS_H
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_SECTIONS_OK 0
#define RM_SECTIONS_INVALID_INPUT 1
#define RM_SECTIONS_TOO_FEW_VERTICES 2
#define RM_SECTIONS_ZERO_AREA 3
#define RM_SECTIONS_OUT_OF_RANGE 4
#define RM_SECTIONS_NULL_POINTER 5
#define RM_SECTIONS_PANIC 6
#define RM_SECTIONS_UNKNOWN_ERROR 7

#define RM_SECTIONS_DETAIL_EXPECTED 1u
#define RM_SECTIONS_DETAIL_FOUND 2u
#define RM_SECTIONS_DETAIL_INDEX 4u
#define RM_SECTIONS_DETAIL_EXPECTED_VALUE 8u
#define RM_SECTIONS_DETAIL_FOUND_VALUE 16u

typedef struct rm_sections_error_detail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} rm_sections_error_detail;

#define RM_SECTIONS_SHAPE_RECTANGLE 0
#define RM_SECTIONS_SHAPE_CIRCLE 1
#define RM_SECTIONS_SHAPE_HOLLOW_CIRCLE 2
#define RM_SECTIONS_SHAPE_HOLLOW_RECTANGLE 3
#define RM_SECTIONS_SHAPE_ELLIPSE 4
#define RM_SECTIONS_SHAPE_HOLLOW_ELLIPSE 5
#define RM_SECTIONS_SHAPE_TRIANGLE 6
#define RM_SECTIONS_SHAPE_TRAPEZOID 7
#define RM_SECTIONS_SHAPE_REGULAR_POLYGON 8
#define RM_SECTIONS_SHAPE_CIRCULAR_SECTOR 9
#define RM_SECTIONS_SHAPE_CIRCULAR_SEGMENT 10
#define RM_SECTIONS_SHAPE_SEMICIRCLE 11
#define RM_SECTIONS_SHAPE_I_SHAPE 12
#define RM_SECTIONS_SHAPE_I_SHAPE_SYMMETRIC 13
#define RM_SECTIONS_SHAPE_CHANNEL 14
#define RM_SECTIONS_SHAPE_TEE 15
#define RM_SECTIONS_SHAPE_ANGLE 16
#define RM_SECTIONS_SHAPE_ANGLE_EQUAL 17
#define RM_SECTIONS_SHAPE_Z_SHAPE 18

typedef struct rm_sections_section {
    double area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2;
    double c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy;
} rm_sections_section;
typedef struct rm_sections_section_f32 {
    float area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2;
    float c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy;
} rm_sections_section_f32;
typedef struct rm_sections_plastic { double zpx, zpy, x_pna, y_pna; } rm_sections_plastic;
typedef struct rm_sections_plastic_f32 { float zpx, zpy, x_pna, y_pna; } rm_sections_plastic_f32;
/* params uses the corresponding shape function's argument order; unused slots are ignored. */
typedef struct rm_sections_part { uint32_t shape; double params[6]; double dx, dy, angle, weight; } rm_sections_part;
typedef struct rm_sections_part_f32 { uint32_t shape; float params[6]; float dx, dy, angle, weight; } rm_sections_part_f32;
typedef struct rm_sections_shear_areas { double asy, asz, ky, kz; } rm_sections_shear_areas;
typedef struct rm_sections_shear_areas_f32 { float asy, asz, ky, kz; } rm_sections_shear_areas_f32;
typedef struct rm_sections_moments { double ixx, iyy, ixy; } rm_sections_moments;
typedef struct rm_sections_moments_f32 { float ixx, iyy, ixy; } rm_sections_moments_f32;
/* Use struct tags: the principal functions share these names in C. */
struct rm_sections_principal { double i1, i2, theta; };
struct rm_sections_principal_f32 { float i1, i2, theta; };

/* Number forms: generated by tools/gen_c_number_forms.py. */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
int32_t rm_sections_torsion_circle_ratio(rm_ratio diameter, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_circle_i64(int64_t diameter, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_ratio(rm_ratio diameter, rm_ratio thickness, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_i64(int64_t diameter, int64_t thickness, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_ratio(rm_ratio width, rm_ratio height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_i64(int64_t width, int64_t height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_ratio(rm_ratio side, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_i64(int64_t side, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_ratio(rm_ratio width, rm_ratio height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_i64(int64_t width, int64_t height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_ratio(rm_ratio ixx, rm_ratio iyy, rm_ratio ixy, rm_ratio area, rm_ratio dx, rm_ratio dy, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_i64(int64_t ixx, int64_t iyy, int64_t ixy, int64_t area, int64_t dx, int64_t dy, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_ratio(rm_ratio ixx, rm_ratio iyy, rm_ratio ixy, rm_ratio angle, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_i64(int64_t ixx, int64_t iyy, int64_t ixy, int64_t angle, rm_sections_moments *out, rm_sections_error_detail *detail);
/* End generated number forms. */

/* Shapes. */
int32_t rm_sections_rectangle(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_rectangle_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_circle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_circle(double diameter, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_circle_f32(float diameter, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_rectangle(double width, double height, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_rectangle_f32(float width, float height, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_rectangle_rounded(double width, double height, double thickness, double outer_radius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_rectangle_rounded_f32(float width, float height, float thickness, float outer_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_ellipse(double width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_ellipse_f32(float width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_ellipse(double width, double height, double inner_width, double inner_height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_hollow_ellipse_f32(float width, float height, float inner_width, float inner_height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_triangle(double base, double height, double apex_offset, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_triangle_f32(float base, float height, float apex_offset, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_trapezoid(double bottom_width, double top_width, double height, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_trapezoid_f32(float bottom_width, float top_width, float height, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_regular_polygon(uint32_t sides, double circumradius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_regular_polygon_f32(uint32_t sides, float circumradius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_sector(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_sector_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_segment(double radius, double half_angle, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_circular_segment_f32(float radius, float half_angle, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_semicircle(double diameter, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_semicircle_f32(float diameter, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape(double depth, double top_width, double top_thickness, double bottom_width, double bottom_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_f32(float depth, float top_width, float top_thickness, float bottom_width, float bottom_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_tee(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_tee_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_tee_filleted(double depth, double flange_width, double flange_thickness, double web_thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_tee_filleted_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_filleted(double leg_x, double leg_y, double thickness, double root_radius, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_filleted_f32(float leg_x, float leg_y, float thickness, float root_radius, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_tapered(double depth, double flange_width, double flange_thickness, double web_thickness, double slope, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_i_shape_symmetric_tapered_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float slope, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_tapered(double depth, double flange_width, double flange_thickness, double web_thickness, double slope, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_channel_tapered_f32(float depth, float flange_width, float flange_thickness, float web_thickness, float slope, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle(double leg_x, double leg_y, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_f32(float leg_x, float leg_y, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_equal(double leg, double thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_angle_equal_f32(float leg, float thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_z_shape(double depth, double flange_width, double flange_thickness, double web_thickness, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_z_shape_f32(float depth, float flange_width, float flange_thickness, float web_thickness, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
/* Polygon and plastic. */
int32_t rm_sections_polygon(const double *xy, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
int32_t rm_sections_polygon_plastic(const double *xy, size_t count, rm_sections_plastic *out, rm_sections_error_detail *detail);
/* Composite. */
int32_t rm_sections_composite(const rm_sections_part *parts, size_t count, rm_sections_section *out, rm_sections_error_detail *detail);
/* Polygon and plastic (f32). */
int32_t rm_sections_polygon_f32(const float *xy, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_polygon_plastic_f32(const float *xy, size_t count, rm_sections_plastic_f32 *out, rm_sections_error_detail *detail);
/* Composite (f32). */
int32_t rm_sections_composite_f32(const rm_sections_part_f32 *parts, size_t count, rm_sections_section_f32 *out, rm_sections_error_detail *detail);
/* Torsion. */
int32_t rm_sections_torsion_circle(double diameter, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_circle_f32(float diameter, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle(double diameter, double thickness, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_hollow_circle_f32(float diameter, float thickness, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse(double width, double height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_ellipse_f32(float width, float height, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle(double side, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_equilateral_triangle_f32(float side, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle(double width, double height, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_rectangle_f32(float width, float height, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_closed(double enclosed_area, const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_open_approx(const double *segments, size_t count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_closed_f32(float enclosed_area, const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_torsion_thin_wall_open_approx_f32(const float *segments, size_t count, float *out, rm_sections_error_detail *detail);
/* Finite-element torsion: nodes are node_count pairs x, y; triangles are triangle_count triples of size_t node indices. */
int32_t rm_sections_fem_torsion_constant(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_warping_constant(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_shear_centre(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double *out, rm_sections_error_detail *detail); /* out: 2 values x, y */
int32_t rm_sections_fem_shear_areas_pilkey(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double poisson_ratio, rm_sections_shear_areas *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_shear_areas_cowper(const double *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, double poisson_ratio, rm_sections_shear_areas *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_torsion_constant_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_warping_constant_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_shear_centre_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float *out, rm_sections_error_detail *detail); /* out: 2 values x, y */
int32_t rm_sections_fem_shear_areas_pilkey_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float poisson_ratio, rm_sections_shear_areas_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_fem_shear_areas_cowper_f32(const float *nodes, size_t node_count, const size_t *triangles, size_t triangle_count, float poisson_ratio, rm_sections_shear_areas_f32 *out, rm_sections_error_detail *detail);
/* Transform. */
int32_t rm_sections_shift(double ixx, double iyy, double ixy, double area, double dx, double dy, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate(double ixx, double iyy, double ixy, double angle, rm_sections_moments *out, rm_sections_error_detail *detail);
int32_t rm_sections_principal(double ixx, double iyy, double ixy, struct rm_sections_principal *out, rm_sections_error_detail *detail);
int32_t rm_sections_shift_f32(float ixx, float iyy, float ixy, float area, float dx, float dy, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_rotate_f32(float ixx, float iyy, float ixy, float angle, rm_sections_moments_f32 *out, rm_sections_error_detail *detail);
int32_t rm_sections_principal_f32(float ixx, float iyy, float ixy, struct rm_sections_principal_f32 *out, rm_sections_error_detail *detail);
/* Status and version. */
int32_t rm_sections_error_kind(int32_t code);
const char *rm_sections_error_kind_name(int32_t code);
const char *rm_sections_status_name(int32_t status);
const char *rm_sections_version(void);

#ifdef __cplusplus
}
#endif
#endif
