! Fortran binding of the ricemath-sections C library (capi/include/ricemath_sections.h).
! Every C function has a bind(c) interface with the same name and the same argument order.
! Scalars are passed by value. Arrays are passed as plain Fortran arrays. The last argument
! of each calculation (detail) is optional: leave it out to pass NULL.
! Each calculation returns a status code: 0 is success. Decode a code with rm_error_kind,
! rm_position and rm_kind_name. A failed call never stops the program.
module ricemath_sections
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_SECTIONS_OK = 0
  integer(c_int32_t), parameter :: RM_SECTIONS_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_SECTIONS_TOO_FEW_VERTICES = 2
  integer(c_int32_t), parameter :: RM_SECTIONS_ZERO_AREA = 3
  integer(c_int32_t), parameter :: RM_SECTIONS_OUT_OF_RANGE = 4
  integer(c_int32_t), parameter :: RM_SECTIONS_NULL_POINTER = 5
  integer(c_int32_t), parameter :: RM_SECTIONS_PANIC = 6
  integer(c_int32_t), parameter :: RM_SECTIONS_UNKNOWN_ERROR = 7

  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_RECTANGLE = 0
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_CIRCLE = 1
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_HOLLOW_CIRCLE = 2
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_HOLLOW_RECTANGLE = 3
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_ELLIPSE = 4
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_HOLLOW_ELLIPSE = 5
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_TRIANGLE = 6
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_TRAPEZOID = 7
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_REGULAR_POLYGON = 8
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_CIRCULAR_SECTOR = 9
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_CIRCULAR_SEGMENT = 10
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_SEMICIRCLE = 11
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_I_SHAPE = 12
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_I_SHAPE_SYMMETRIC = 13
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_CHANNEL = 14
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_TEE = 15
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_ANGLE = 16
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_ANGLE_EQUAL = 17
  integer(c_int32_t), parameter :: RM_SECTIONS_SHAPE_Z_SHAPE = 18

  type, bind(c) :: rm_sections_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_sections_error_detail

  type, bind(c) :: rm_sections_section
    real(c_double) :: area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2
    real(c_double) :: c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right
    real(c_double) :: zpx, zpy
  end type rm_sections_section
  type, bind(c) :: rm_sections_section_f32
    real(c_float) :: area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2
    real(c_float) :: c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right
    real(c_float) :: zpx, zpy
  end type rm_sections_section_f32
  type, bind(c) :: rm_sections_plastic
    real(c_double) :: zpx, zpy, x_pna, y_pna
  end type rm_sections_plastic
  type, bind(c) :: rm_sections_plastic_f32
    real(c_float) :: zpx, zpy, x_pna, y_pna
  end type rm_sections_plastic_f32
  type, bind(c) :: rm_sections_part
    integer(c_int32_t) :: shape
    real(c_double) :: params(6)
    real(c_double) :: dx, dy, angle, weight
  end type rm_sections_part
  type, bind(c) :: rm_sections_part_f32
    integer(c_int32_t) :: shape
    real(c_float) :: params(6)
    real(c_float) :: dx, dy, angle, weight
  end type rm_sections_part_f32
  type, bind(c) :: rm_sections_shear_areas
    real(c_double) :: asy, asz, ky, kz
  end type rm_sections_shear_areas
  type, bind(c) :: rm_sections_shear_areas_f32
    real(c_float) :: asy, asz, ky, kz
  end type rm_sections_shear_areas_f32
  type, bind(c) :: rm_sections_moments
    real(c_double) :: ixx, iyy, ixy
  end type rm_sections_moments
  type, bind(c) :: rm_sections_moments_f32
    real(c_float) :: ixx, iyy, ixy
  end type rm_sections_moments_f32
  type, bind(c) :: rm_sections_principal
    real(c_double) :: i1, i2, theta
  end type rm_sections_principal
  type, bind(c) :: rm_sections_principal_f32
    real(c_float) :: i1, i2, theta
  end type rm_sections_principal_f32

  interface
    integer(c_int32_t) function rm_sections_rectangle(width, height, out, detail) &
        bind(c, name='rm_sections_rectangle')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_rectangle
    integer(c_int32_t) function rm_sections_rectangle_f32(width, height, out, detail) &
        bind(c, name='rm_sections_rectangle_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_rectangle_f32
    integer(c_int32_t) function rm_sections_circle(diameter, out, detail) &
        bind(c, name='rm_sections_circle')
      import
      real(c_double), value :: diameter
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circle
    integer(c_int32_t) function rm_sections_circle_f32(diameter, out, detail) &
        bind(c, name='rm_sections_circle_f32')
      import
      real(c_float), value :: diameter
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circle_f32
    integer(c_int32_t) function rm_sections_hollow_circle(diameter, thickness, out, detail) &
        bind(c, name='rm_sections_hollow_circle')
      import
      real(c_double), value :: diameter
      real(c_double), value :: thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_circle
    integer(c_int32_t) function rm_sections_hollow_circle_f32(diameter, thickness, out, detail) &
        bind(c, name='rm_sections_hollow_circle_f32')
      import
      real(c_float), value :: diameter
      real(c_float), value :: thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_circle_f32
    integer(c_int32_t) function rm_sections_hollow_rectangle(width, height, thickness, out, &
        detail) &
        bind(c, name='rm_sections_hollow_rectangle')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), value :: thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_rectangle
    integer(c_int32_t) function rm_sections_hollow_rectangle_f32(width, height, thickness, out, &
        detail) &
        bind(c, name='rm_sections_hollow_rectangle_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), value :: thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_rectangle_f32
    integer(c_int32_t) function rm_sections_ellipse(width, height, out, detail) &
        bind(c, name='rm_sections_ellipse')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_ellipse
    integer(c_int32_t) function rm_sections_ellipse_f32(width, height, out, detail) &
        bind(c, name='rm_sections_ellipse_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_ellipse_f32
    integer(c_int32_t) function rm_sections_hollow_ellipse(width, height, inner_width, &
        inner_height, out, detail) &
        bind(c, name='rm_sections_hollow_ellipse')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), value :: inner_width
      real(c_double), value :: inner_height
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_ellipse
    integer(c_int32_t) function rm_sections_hollow_ellipse_f32(width, height, inner_width, &
        inner_height, out, detail) &
        bind(c, name='rm_sections_hollow_ellipse_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), value :: inner_width
      real(c_float), value :: inner_height
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_ellipse_f32
    integer(c_int32_t) function rm_sections_triangle(base, height, apex_offset, out, detail) &
        bind(c, name='rm_sections_triangle')
      import
      real(c_double), value :: base
      real(c_double), value :: height
      real(c_double), value :: apex_offset
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_triangle
    integer(c_int32_t) function rm_sections_triangle_f32(base, height, apex_offset, out, detail) &
        bind(c, name='rm_sections_triangle_f32')
      import
      real(c_float), value :: base
      real(c_float), value :: height
      real(c_float), value :: apex_offset
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_triangle_f32
    integer(c_int32_t) function rm_sections_trapezoid(bottom_width, top_width, height, out, &
        detail) &
        bind(c, name='rm_sections_trapezoid')
      import
      real(c_double), value :: bottom_width
      real(c_double), value :: top_width
      real(c_double), value :: height
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_trapezoid
    integer(c_int32_t) function rm_sections_trapezoid_f32(bottom_width, top_width, height, out, &
        detail) &
        bind(c, name='rm_sections_trapezoid_f32')
      import
      real(c_float), value :: bottom_width
      real(c_float), value :: top_width
      real(c_float), value :: height
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_trapezoid_f32
    integer(c_int32_t) function rm_sections_regular_polygon(sides, circumradius, out, detail) &
        bind(c, name='rm_sections_regular_polygon')
      import
      integer(c_int32_t), value :: sides
      real(c_double), value :: circumradius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_regular_polygon
    integer(c_int32_t) function rm_sections_regular_polygon_f32(sides, circumradius, out, detail) &
        bind(c, name='rm_sections_regular_polygon_f32')
      import
      integer(c_int32_t), value :: sides
      real(c_float), value :: circumradius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_regular_polygon_f32
    integer(c_int32_t) function rm_sections_circular_sector(radius, half_angle, out, detail) &
        bind(c, name='rm_sections_circular_sector')
      import
      real(c_double), value :: radius
      real(c_double), value :: half_angle
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circular_sector
    integer(c_int32_t) function rm_sections_circular_sector_f32(radius, half_angle, out, detail) &
        bind(c, name='rm_sections_circular_sector_f32')
      import
      real(c_float), value :: radius
      real(c_float), value :: half_angle
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circular_sector_f32
    integer(c_int32_t) function rm_sections_circular_segment(radius, half_angle, out, detail) &
        bind(c, name='rm_sections_circular_segment')
      import
      real(c_double), value :: radius
      real(c_double), value :: half_angle
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circular_segment
    integer(c_int32_t) function rm_sections_circular_segment_f32(radius, half_angle, out, detail) &
        bind(c, name='rm_sections_circular_segment_f32')
      import
      real(c_float), value :: radius
      real(c_float), value :: half_angle
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_circular_segment_f32
    integer(c_int32_t) function rm_sections_semicircle(diameter, out, detail) &
        bind(c, name='rm_sections_semicircle')
      import
      real(c_double), value :: diameter
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_semicircle
    integer(c_int32_t) function rm_sections_semicircle_f32(diameter, out, detail) &
        bind(c, name='rm_sections_semicircle_f32')
      import
      real(c_float), value :: diameter
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_semicircle_f32
    integer(c_int32_t) function rm_sections_i_shape(depth, top_width, top_thickness, &
        bottom_width, bottom_thickness, web_thickness, out, detail) &
        bind(c, name='rm_sections_i_shape')
      import
      real(c_double), value :: depth
      real(c_double), value :: top_width
      real(c_double), value :: top_thickness
      real(c_double), value :: bottom_width
      real(c_double), value :: bottom_thickness
      real(c_double), value :: web_thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape
    integer(c_int32_t) function rm_sections_i_shape_f32(depth, top_width, top_thickness, &
        bottom_width, bottom_thickness, web_thickness, out, detail) &
        bind(c, name='rm_sections_i_shape_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: top_width
      real(c_float), value :: top_thickness
      real(c_float), value :: bottom_width
      real(c_float), value :: bottom_thickness
      real(c_float), value :: web_thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_f32
    integer(c_int32_t) function rm_sections_i_shape_symmetric(depth, flange_width, &
        flange_thickness, web_thickness, out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric
    integer(c_int32_t) function rm_sections_i_shape_symmetric_f32(depth, flange_width, &
        flange_thickness, web_thickness, out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric_f32
    integer(c_int32_t) function rm_sections_hollow_rectangle_rounded( &
        width, height, thickness, outer_radius, &
        out, detail) &
        bind(c, name='rm_sections_hollow_rectangle_rounded')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), value :: thickness
      real(c_double), value :: outer_radius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_rectangle_rounded
    integer(c_int32_t) function rm_sections_hollow_rectangle_rounded_f32( &
        width, height, thickness, outer_radius, &
        out, detail) &
        bind(c, name='rm_sections_hollow_rectangle_rounded_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), value :: thickness
      real(c_float), value :: outer_radius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_hollow_rectangle_rounded_f32
    integer(c_int32_t) function rm_sections_i_shape_symmetric_filleted( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric_filleted')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      real(c_double), value :: root_radius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric_filleted
    integer(c_int32_t) function rm_sections_i_shape_symmetric_filleted_f32( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric_filleted_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      real(c_float), value :: root_radius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric_filleted_f32
    integer(c_int32_t) function rm_sections_channel_filleted( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_channel_filleted')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      real(c_double), value :: root_radius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel_filleted
    integer(c_int32_t) function rm_sections_channel_filleted_f32( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_channel_filleted_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      real(c_float), value :: root_radius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel_filleted_f32
    integer(c_int32_t) function rm_sections_tee_filleted( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_tee_filleted')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      real(c_double), value :: root_radius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_tee_filleted
    integer(c_int32_t) function rm_sections_tee_filleted_f32( &
        depth, flange_width, flange_thickness, web_thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_tee_filleted_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      real(c_float), value :: root_radius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_tee_filleted_f32
    integer(c_int32_t) function rm_sections_angle_filleted( &
        leg_x, leg_y, thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_angle_filleted')
      import
      real(c_double), value :: leg_x
      real(c_double), value :: leg_y
      real(c_double), value :: thickness
      real(c_double), value :: root_radius
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle_filleted
    integer(c_int32_t) function rm_sections_angle_filleted_f32( &
        leg_x, leg_y, thickness, root_radius, &
        out, detail) &
        bind(c, name='rm_sections_angle_filleted_f32')
      import
      real(c_float), value :: leg_x
      real(c_float), value :: leg_y
      real(c_float), value :: thickness
      real(c_float), value :: root_radius
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle_filleted_f32
    integer(c_int32_t) function rm_sections_i_shape_symmetric_tapered( &
        depth, flange_width, flange_thickness, web_thickness, slope, &
        out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric_tapered')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      real(c_double), value :: slope
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric_tapered
    integer(c_int32_t) function rm_sections_i_shape_symmetric_tapered_f32( &
        depth, flange_width, flange_thickness, web_thickness, slope, &
        out, detail) &
        bind(c, name='rm_sections_i_shape_symmetric_tapered_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      real(c_float), value :: slope
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_i_shape_symmetric_tapered_f32
    integer(c_int32_t) function rm_sections_channel_tapered( &
        depth, flange_width, flange_thickness, web_thickness, slope, &
        out, detail) &
        bind(c, name='rm_sections_channel_tapered')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      real(c_double), value :: slope
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel_tapered
    integer(c_int32_t) function rm_sections_channel_tapered_f32( &
        depth, flange_width, flange_thickness, web_thickness, slope, &
        out, detail) &
        bind(c, name='rm_sections_channel_tapered_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      real(c_float), value :: slope
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel_tapered_f32
    integer(c_int32_t) function rm_sections_channel(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_channel')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel
    integer(c_int32_t) function rm_sections_channel_f32(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_channel_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_channel_f32
    integer(c_int32_t) function rm_sections_tee(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_tee')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_tee
    integer(c_int32_t) function rm_sections_tee_f32(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_tee_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_tee_f32
    integer(c_int32_t) function rm_sections_angle(leg_x, leg_y, thickness, out, detail) &
        bind(c, name='rm_sections_angle')
      import
      real(c_double), value :: leg_x
      real(c_double), value :: leg_y
      real(c_double), value :: thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle
    integer(c_int32_t) function rm_sections_angle_f32(leg_x, leg_y, thickness, out, detail) &
        bind(c, name='rm_sections_angle_f32')
      import
      real(c_float), value :: leg_x
      real(c_float), value :: leg_y
      real(c_float), value :: thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle_f32
    integer(c_int32_t) function rm_sections_angle_equal(leg, thickness, out, detail) &
        bind(c, name='rm_sections_angle_equal')
      import
      real(c_double), value :: leg
      real(c_double), value :: thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle_equal
    integer(c_int32_t) function rm_sections_angle_equal_f32(leg, thickness, out, detail) &
        bind(c, name='rm_sections_angle_equal_f32')
      import
      real(c_float), value :: leg
      real(c_float), value :: thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_angle_equal_f32
    integer(c_int32_t) function rm_sections_z_shape(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_z_shape')
      import
      real(c_double), value :: depth
      real(c_double), value :: flange_width
      real(c_double), value :: flange_thickness
      real(c_double), value :: web_thickness
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_z_shape
    integer(c_int32_t) function rm_sections_z_shape_f32(depth, flange_width, flange_thickness, &
        web_thickness, out, detail) &
        bind(c, name='rm_sections_z_shape_f32')
      import
      real(c_float), value :: depth
      real(c_float), value :: flange_width
      real(c_float), value :: flange_thickness
      real(c_float), value :: web_thickness
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_z_shape_f32
    integer(c_int32_t) function rm_sections_polygon(xy, count, out, detail) &
        bind(c, name='rm_sections_polygon')
      import
      real(c_double), intent(in) :: xy(*)
      integer(c_size_t), value :: count
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_polygon
    integer(c_int32_t) function rm_sections_polygon_plastic(xy, count, out, detail) &
        bind(c, name='rm_sections_polygon_plastic')
      import
      real(c_double), intent(in) :: xy(*)
      integer(c_size_t), value :: count
      type(rm_sections_plastic), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_polygon_plastic
    integer(c_int32_t) function rm_sections_composite(parts, count, out, detail) &
        bind(c, name='rm_sections_composite')
      import
      type(rm_sections_part), intent(in) :: parts(*)
      integer(c_size_t), value :: count
      type(rm_sections_section), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_composite
    integer(c_int32_t) function rm_sections_polygon_f32(xy, count, out, detail) &
        bind(c, name='rm_sections_polygon_f32')
      import
      real(c_float), intent(in) :: xy(*)
      integer(c_size_t), value :: count
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_polygon_f32
    integer(c_int32_t) function rm_sections_polygon_plastic_f32(xy, count, out, detail) &
        bind(c, name='rm_sections_polygon_plastic_f32')
      import
      real(c_float), intent(in) :: xy(*)
      integer(c_size_t), value :: count
      type(rm_sections_plastic_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_polygon_plastic_f32
    integer(c_int32_t) function rm_sections_composite_f32(parts, count, out, detail) &
        bind(c, name='rm_sections_composite_f32')
      import
      type(rm_sections_part_f32), intent(in) :: parts(*)
      integer(c_size_t), value :: count
      type(rm_sections_section_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_composite_f32
    integer(c_int32_t) function rm_sections_torsion_circle_f32(diameter, out, detail) &
        bind(c, name='rm_sections_torsion_circle_f32')
      import
      real(c_float), value :: diameter
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_circle_f32
    integer(c_int32_t) function rm_sections_torsion_hollow_circle_f32(diameter, thickness, out, &
        detail) &
        bind(c, name='rm_sections_torsion_hollow_circle_f32')
      import
      real(c_float), value :: diameter
      real(c_float), value :: thickness
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_hollow_circle_f32
    integer(c_int32_t) function rm_sections_torsion_ellipse_f32(width, height, out, detail) &
        bind(c, name='rm_sections_torsion_ellipse_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_ellipse_f32
    integer(c_int32_t) function rm_sections_torsion_equilateral_triangle_f32(side, out, detail) &
        bind(c, name='rm_sections_torsion_equilateral_triangle_f32')
      import
      real(c_float), value :: side
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_equilateral_triangle_f32
    integer(c_int32_t) function rm_sections_torsion_rectangle_f32(width, height, out, detail) &
        bind(c, name='rm_sections_torsion_rectangle_f32')
      import
      real(c_float), value :: width
      real(c_float), value :: height
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_rectangle_f32
    integer(c_int32_t) function rm_sections_torsion_thin_wall_closed(enclosed_area, segments, &
        count, out, detail) &
        bind(c, name='rm_sections_torsion_thin_wall_closed')
      import
      real(c_double), value :: enclosed_area
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: count
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_thin_wall_closed
    integer(c_int32_t) function rm_sections_torsion_thin_wall_open_approx(segments, count, out, &
        detail) &
        bind(c, name='rm_sections_torsion_thin_wall_open_approx')
      import
      real(c_double), intent(in) :: segments(*)
      integer(c_size_t), value :: count
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_thin_wall_open_approx
    integer(c_int32_t) function rm_sections_torsion_thin_wall_closed_f32(enclosed_area, &
        segments, count, out, detail) &
        bind(c, name='rm_sections_torsion_thin_wall_closed_f32')
      import
      real(c_float), value :: enclosed_area
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: count
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_thin_wall_closed_f32
    integer(c_int32_t) function rm_sections_torsion_thin_wall_open_approx_f32(segments, count, &
        out, detail) &
        bind(c, name='rm_sections_torsion_thin_wall_open_approx_f32')
      import
      real(c_float), intent(in) :: segments(*)
      integer(c_size_t), value :: count
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_thin_wall_open_approx_f32
    integer(c_int32_t) function rm_sections_fem_torsion_constant(nodes, node_count, triangles, &
        triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_torsion_constant')
      import
      real(c_double), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_torsion_constant
    integer(c_int32_t) function rm_sections_fem_warping_constant(nodes, node_count, triangles, &
        triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_warping_constant')
      import
      real(c_double), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_warping_constant
    integer(c_int32_t) function rm_sections_fem_shear_centre(nodes, node_count, triangles, &
        triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_shear_centre')
      import
      real(c_double), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_double), intent(out) :: out(2)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_centre
    integer(c_int32_t) function rm_sections_fem_shear_areas_pilkey(nodes, node_count, &
        triangles, triangle_count, poisson_ratio, out, detail) &
        bind(c, name='rm_sections_fem_shear_areas_pilkey')
      import
      real(c_double), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_double), value :: poisson_ratio
      type(rm_sections_shear_areas), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_areas_pilkey
    integer(c_int32_t) function rm_sections_fem_shear_areas_cowper(nodes, node_count, &
        triangles, triangle_count, poisson_ratio, out, detail) &
        bind(c, name='rm_sections_fem_shear_areas_cowper')
      import
      real(c_double), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_double), value :: poisson_ratio
      type(rm_sections_shear_areas), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_areas_cowper
    integer(c_int32_t) function rm_sections_fem_torsion_constant_f32(nodes, node_count, &
        triangles, triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_torsion_constant_f32')
      import
      real(c_float), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_torsion_constant_f32
    integer(c_int32_t) function rm_sections_fem_warping_constant_f32(nodes, node_count, &
        triangles, triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_warping_constant_f32')
      import
      real(c_float), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_warping_constant_f32
    integer(c_int32_t) function rm_sections_fem_shear_centre_f32(nodes, node_count, triangles, &
        triangle_count, out, detail) &
        bind(c, name='rm_sections_fem_shear_centre_f32')
      import
      real(c_float), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_float), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_centre_f32
    integer(c_int32_t) function rm_sections_fem_shear_areas_pilkey_f32(nodes, node_count, &
        triangles, triangle_count, poisson_ratio, out, detail) &
        bind(c, name='rm_sections_fem_shear_areas_pilkey_f32')
      import
      real(c_float), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_float), value :: poisson_ratio
      type(rm_sections_shear_areas_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_areas_pilkey_f32
    integer(c_int32_t) function rm_sections_fem_shear_areas_cowper_f32(nodes, node_count, &
        triangles, triangle_count, poisson_ratio, out, detail) &
        bind(c, name='rm_sections_fem_shear_areas_cowper_f32')
      import
      real(c_float), intent(in) :: nodes(*)
      integer(c_size_t), value :: node_count
      integer(c_size_t), intent(in) :: triangles(*)
      integer(c_size_t), value :: triangle_count
      real(c_float), value :: poisson_ratio
      type(rm_sections_shear_areas_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_fem_shear_areas_cowper_f32
    integer(c_int32_t) function rm_sections_shift_f32(ixx, iyy, ixy, area, dx, dy, out, detail) &
        bind(c, name='rm_sections_shift_f32')
      import
      real(c_float), value :: ixx
      real(c_float), value :: iyy
      real(c_float), value :: ixy
      real(c_float), value :: area
      real(c_float), value :: dx
      real(c_float), value :: dy
      type(rm_sections_moments_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_shift_f32
    integer(c_int32_t) function rm_sections_rotate_f32(ixx, iyy, ixy, angle, out, detail) &
        bind(c, name='rm_sections_rotate_f32')
      import
      real(c_float), value :: ixx
      real(c_float), value :: iyy
      real(c_float), value :: ixy
      real(c_float), value :: angle
      type(rm_sections_moments_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_rotate_f32
    integer(c_int32_t) function rm_sections_principal_f32(ixx, iyy, ixy, out, detail) &
        bind(c, name='rm_sections_principal_f32')
      import
      real(c_float), value :: ixx
      real(c_float), value :: iyy
      real(c_float), value :: ixy
      type(rm_sections_principal_f32), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_principal_f32
    integer(c_int32_t) function rm_sections_error_kind(code) &
        bind(c, name='rm_sections_error_kind')
      import
      integer(c_int32_t), value :: code
    end function rm_sections_error_kind
    type(c_ptr) function rm_sections_error_kind_name(code) &
        bind(c, name='rm_sections_error_kind_name')
      import
      integer(c_int32_t), value :: code
    end function rm_sections_error_kind_name
    type(c_ptr) function rm_sections_status_name(status) &
        bind(c, name='rm_sections_status_name')
      import
      integer(c_int32_t), value :: status
    end function rm_sections_status_name
    type(c_ptr) function rm_sections_version() &
        bind(c, name='rm_sections_version')
      import
    end function rm_sections_version
  end interface


  interface rm_sections_torsion_circle
    integer(c_int32_t) function rm_sections_torsion_circle(diameter, out, detail) &
        bind(c, name='rm_sections_torsion_circle')
      import
      real(c_double), value :: diameter
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_circle
    module procedure rm_sections_torsion_circle_u
  end interface rm_sections_torsion_circle
  interface rm_sections_torsion_hollow_circle
    integer(c_int32_t) function rm_sections_torsion_hollow_circle(diameter, thickness, out, &
        detail) &
        bind(c, name='rm_sections_torsion_hollow_circle')
      import
      real(c_double), value :: diameter
      real(c_double), value :: thickness
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_hollow_circle
    module procedure rm_sections_torsion_hollow_circle_u
  end interface rm_sections_torsion_hollow_circle
  interface rm_sections_torsion_ellipse
    integer(c_int32_t) function rm_sections_torsion_ellipse(width, height, out, detail) &
        bind(c, name='rm_sections_torsion_ellipse')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_ellipse
    module procedure rm_sections_torsion_ellipse_u
  end interface rm_sections_torsion_ellipse
  interface rm_sections_torsion_equilateral_triangle
    integer(c_int32_t) function rm_sections_torsion_equilateral_triangle(side, out, detail) &
        bind(c, name='rm_sections_torsion_equilateral_triangle')
      import
      real(c_double), value :: side
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_equilateral_triangle
    module procedure rm_sections_torsion_equilateral_triangle_u
  end interface rm_sections_torsion_equilateral_triangle
  interface rm_sections_torsion_rectangle
    integer(c_int32_t) function rm_sections_torsion_rectangle(width, height, out, detail) &
        bind(c, name='rm_sections_torsion_rectangle')
      import
      real(c_double), value :: width
      real(c_double), value :: height
      real(c_double), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_torsion_rectangle
    module procedure rm_sections_torsion_rectangle_u
  end interface rm_sections_torsion_rectangle
  interface rm_sections_shift
    integer(c_int32_t) function rm_sections_shift(ixx, iyy, ixy, area, dx, dy, out, detail) &
        bind(c, name='rm_sections_shift')
      import
      real(c_double), value :: ixx
      real(c_double), value :: iyy
      real(c_double), value :: ixy
      real(c_double), value :: area
      real(c_double), value :: dx
      real(c_double), value :: dy
      type(rm_sections_moments), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_shift
    module procedure rm_sections_shift_u
  end interface rm_sections_shift
  interface rm_sections_principal
    integer(c_int32_t) function rm_sections_principal(ixx, iyy, ixy, out, detail) &
        bind(c, name='rm_sections_principal')
      import
      real(c_double), value :: ixx
      real(c_double), value :: iyy
      real(c_double), value :: ixy
      type(rm_sections_principal), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_principal
    module procedure rm_sections_principal_u
  end interface rm_sections_principal
  interface rm_sections_rotate
    integer(c_int32_t) function rm_sections_rotate(ixx, iyy, ixy, angle, out, detail) &
        bind(c, name='rm_sections_rotate')
      import
      real(c_double), value :: ixx
      real(c_double), value :: iyy
      real(c_double), value :: ixy
      real(c_double), value :: angle
      type(rm_sections_moments), intent(out) :: out
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_sections_rotate
    module procedure rm_sections_rotate_u
  end interface rm_sections_rotate



  ! BEGIN GENERATED UNCERTAIN DECLARATIONS (tools/gen_uncertain_fortran.py; do not edit by hand)
  ! Optional uncertain numbers. A caller who does not want uncertainty never uses these names: each generic
  ! name below is the name of the plain procedure, and the plain procedure stays a specific procedure of it.
  ! The _u procedures call the C functions with the ending _propagate.
  ! ALWAYS READ the note component of each output: status 0 does not mean note 0.

  integer(c_int32_t), parameter :: RM_NOTE_NEAR_LIMIT = 1
  integer(c_int32_t), parameter :: RM_NOTE_UNAVAILABLE = 2

  ! One measured number: value and standard deviation (in the unit of the value).
  type :: measured
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
  end type measured

  ! One uncertain output: value, std_dev, note (0, or kind + 256 * (input position + 1)) and the
  ! gradient (the partial derivative of each input, in the order of the plain procedure).
  type :: measured_out
    real(c_double) :: value = 0.0_c_double
    real(c_double) :: std_dev = 0.0_c_double
    integer(c_int32_t) :: note = 0
    integer :: n_grad = 0
    real(c_double) :: grad(6) = 0.0_c_double
  end type measured_out

  type :: moments_u
    type(measured_out) :: ixx, iyy, ixy
  end type moments_u

  ! The uncertain form of principal: the larger moment, the smaller moment and the angle.
  type :: principal_u
    type(measured_out) :: i1, i2, theta
  end type principal_u

  interface
    function rm_cnote_text(note) bind(c, name='rm_sections_note_text')
      import
      integer(c_int32_t), value :: note
      type(c_ptr) :: rm_cnote_text
    end function rm_cnote_text
    integer(c_int32_t) function rm_cprop_torsion_circle(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_torsion_circle_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_torsion_circle
    integer(c_int32_t) function rm_cprop_torsion_hollow_circle(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_torsion_hollow_circle_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_torsion_hollow_circle
    integer(c_int32_t) function rm_cprop_torsion_ellipse(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_torsion_ellipse_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_torsion_ellipse
    integer(c_int32_t) function rm_cprop_torsion_equilateral_triangle(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_torsion_equilateral_triangle_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_torsion_equilateral_triangle
    integer(c_int32_t) function rm_cprop_torsion_rectangle(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_torsion_rectangle_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_torsion_rectangle
    integer(c_int32_t) function rm_cprop_shift(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_shift_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_shift
    integer(c_int32_t) function rm_cprop_rotate(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_rotate_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_rotate
    integer(c_int32_t) function rm_cprop_principal(value, std_dev, corr, ov, os, on, og, detail) &
        bind(c, name='rm_sections_principal_propagate')
      import
      real(c_double), intent(in) :: value(*), std_dev(*)
      real(c_double), intent(in), optional :: corr(*)
      real(c_double), intent(out) :: ov(*), os(*), og(*)
      integer(c_int32_t), intent(out) :: on(*)
      type(rm_sections_error_detail), intent(inout), optional :: detail
    end function rm_cprop_principal
  end interface
  ! END GENERATED UNCERTAIN DECLARATIONS

contains

  ! Copy a C string (a static string of the library) into a Fortran string.
  function rm_c_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: c(:)
    integer :: n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, c, [4096])
    n = 0
    do while (n < 4096)
      if (c(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(c(1:n), s)
  end function rm_c_string

  ! The kind of a status code: 0 ok, 1 invalid input, ... 7 unknown error.
  integer function rm_kind(code)
    integer(c_int32_t), intent(in) :: code
    rm_kind = int(rm_sections_error_kind(code))
  end function rm_kind

  ! The name of the kind of a status code, for example "invalid_input".
  function rm_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = rm_c_string(rm_sections_error_kind_name(code))
  end function rm_kind_name

  ! The zero-based position of the C argument that caused the error, or -1 if there is none.
  integer function rm_position(code)
    integer(c_int32_t), intent(in) :: code
    rm_position = int(code / 256) - 1
    if (code <= 0) rm_position = -1
  end function rm_position

  ! The version text of the C library.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = rm_c_string(rm_sections_version())
  end function rm_version

  ! The reason text of an error detail (empty if the call succeeded).
  function rm_detail_reason(d) result(s)
    type(rm_sections_error_detail), intent(in) :: d
    character(len=:), allocatable :: s
    integer :: n
    n = 0
    do while (n < 128)
      if (d%reason(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: s)
    s = transfer(d%reason(1:n), s)
  end function rm_detail_reason




  ! BEGIN GENERATED UNCERTAIN PROCEDURES (do not edit by hand)

  ! The text of a note (empty for note 0).
  function rm_note_text(note) result(s)
    integer(c_int32_t), intent(in) :: note
    character(len=:), allocatable :: s
    s = rm_c_string(rm_cnote_text(note))
  end function rm_note_text

  ! The kind of a note: 0 none, 1 near_limit, 2 unavailable.
  integer function rm_note_kind(note)
    integer(c_int32_t), intent(in) :: note
    rm_note_kind = int(iand(note, 255_c_int32_t))
  end function rm_note_kind

  ! The zero-based position of the input that a note names, or -1.
  integer function rm_note_input(note)
    integer(c_int32_t), intent(in) :: note
    rm_note_input = int(note / 256) - 1
    if (note <= 0) rm_note_input = -1
  end function rm_note_input

  ! Fill one measured_out from the arrays of a _propagate call.
  subroutine rm_u_fill(o, v, s, nt, g, n)
    type(measured_out), intent(out) :: o
    real(c_double), intent(in) :: v, s, g(:)
    integer(c_int32_t), intent(in) :: nt
    integer, intent(in) :: n
    o%value = v
    o%std_dev = s
    o%note = nt
    o%n_grad = n
    o%grad(1:n) = g(1:n)
  end subroutine rm_u_fill

  integer(c_int32_t) function rm_sections_torsion_circle_u(diameter, out, detail, corr) result(status)
    type(measured), intent(in) :: diameter
    type(measured_out), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(1,1)
    real(c_double) :: v(1), s(1), c(1), ov(1), os(1), g(1)
    integer(c_int32_t) :: on(1)
    v = [diameter%value]
    s = [diameter%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [1])
      status = rm_cprop_torsion_circle(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_torsion_circle(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out, ov(1), os(1), on(1), g, 1)
  end function rm_sections_torsion_circle_u

  integer(c_int32_t) function rm_sections_torsion_hollow_circle_u(diameter, thickness, out, detail, corr) result(status)
    type(measured), intent(in) :: diameter
    type(measured), intent(in) :: thickness
    type(measured_out), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(2,2)
    real(c_double) :: v(2), s(2), c(4), ov(1), os(1), g(2)
    integer(c_int32_t) :: on(1)
    v = [diameter%value, thickness%value]
    s = [diameter%std_dev, thickness%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [4])
      status = rm_cprop_torsion_hollow_circle(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_torsion_hollow_circle(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out, ov(1), os(1), on(1), g, 2)
  end function rm_sections_torsion_hollow_circle_u

  integer(c_int32_t) function rm_sections_torsion_ellipse_u(width, height, out, detail, corr) result(status)
    type(measured), intent(in) :: width
    type(measured), intent(in) :: height
    type(measured_out), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(2,2)
    real(c_double) :: v(2), s(2), c(4), ov(1), os(1), g(2)
    integer(c_int32_t) :: on(1)
    v = [width%value, height%value]
    s = [width%std_dev, height%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [4])
      status = rm_cprop_torsion_ellipse(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_torsion_ellipse(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out, ov(1), os(1), on(1), g, 2)
  end function rm_sections_torsion_ellipse_u

  integer(c_int32_t) function rm_sections_torsion_equilateral_triangle_u(side, out, detail, corr) result(status)
    type(measured), intent(in) :: side
    type(measured_out), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(1,1)
    real(c_double) :: v(1), s(1), c(1), ov(1), os(1), g(1)
    integer(c_int32_t) :: on(1)
    v = [side%value]
    s = [side%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [1])
      status = rm_cprop_torsion_equilateral_triangle(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_torsion_equilateral_triangle(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out, ov(1), os(1), on(1), g, 1)
  end function rm_sections_torsion_equilateral_triangle_u

  integer(c_int32_t) function rm_sections_torsion_rectangle_u(width, height, out, detail, corr) result(status)
    type(measured), intent(in) :: width
    type(measured), intent(in) :: height
    type(measured_out), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(2,2)
    real(c_double) :: v(2), s(2), c(4), ov(1), os(1), g(2)
    integer(c_int32_t) :: on(1)
    v = [width%value, height%value]
    s = [width%std_dev, height%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [4])
      status = rm_cprop_torsion_rectangle(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_torsion_rectangle(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out, ov(1), os(1), on(1), g, 2)
  end function rm_sections_torsion_rectangle_u

  integer(c_int32_t) function rm_sections_shift_u(ixx, iyy, ixy, area, dx, dy, out, detail, corr) result(status)
    type(measured), intent(in) :: ixx
    type(measured), intent(in) :: iyy
    type(measured), intent(in) :: ixy
    type(measured), intent(in) :: area
    type(measured), intent(in) :: dx
    type(measured), intent(in) :: dy
    type(moments_u), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(6,6)
    real(c_double) :: v(6), s(6), c(36), ov(3), os(3), g(18)
    integer(c_int32_t) :: on(3)
    v = [ixx%value, iyy%value, ixy%value, area%value, dx%value, dy%value]
    s = [ixx%std_dev, iyy%std_dev, ixy%std_dev, area%std_dev, dx%std_dev, dy%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [36])
      status = rm_cprop_shift(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_shift(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out%ixx, ov(1), os(1), on(1), g(1:6), 6)
    call rm_u_fill(out%iyy, ov(2), os(2), on(2), g(7:12), 6)
    call rm_u_fill(out%ixy, ov(3), os(3), on(3), g(13:18), 6)
  end function rm_sections_shift_u

  integer(c_int32_t) function rm_sections_rotate_u(ixx, iyy, ixy, angle, out, detail, corr) result(status)
    type(measured), intent(in) :: ixx
    type(measured), intent(in) :: iyy
    type(measured), intent(in) :: ixy
    type(measured), intent(in) :: angle
    type(moments_u), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(4,4)
    real(c_double) :: v(4), s(4), c(16), ov(3), os(3), g(12)
    integer(c_int32_t) :: on(3)
    v = [ixx%value, iyy%value, ixy%value, angle%value]
    s = [ixx%std_dev, iyy%std_dev, ixy%std_dev, angle%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [16])
      status = rm_cprop_rotate(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_rotate(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out%ixx, ov(1), os(1), on(1), g(1:4), 4)
    call rm_u_fill(out%iyy, ov(2), os(2), on(2), g(5:8), 4)
    call rm_u_fill(out%ixy, ov(3), os(3), on(3), g(9:12), 4)
  end function rm_sections_rotate_u

  integer(c_int32_t) function rm_sections_principal_u(ixx, iyy, ixy, out, detail, corr) result(status)
    type(measured), intent(in) :: ixx
    type(measured), intent(in) :: iyy
    type(measured), intent(in) :: ixy
    type(principal_u), intent(out) :: out
    type(rm_sections_error_detail), intent(inout), optional :: detail
    real(c_double), intent(in), optional :: corr(3,3)
    real(c_double) :: v(3), s(3), c(9), ov(3), os(3), g(9)
    integer(c_int32_t) :: on(3)
    v = [ixx%value, iyy%value, ixy%value]
    s = [ixx%std_dev, iyy%std_dev, ixy%std_dev]
    ov = 0.0_c_double
    os = 0.0_c_double
    on = 0
    g = 0.0_c_double
    if (present(corr)) then
      c = reshape(transpose(corr), [9])
      status = rm_cprop_principal(v, s, c, ov, os, on, g, detail)
    else
      status = rm_cprop_principal(v, s, ov=ov, os=os, on=on, og=g, detail=detail)
    end if
    if (status /= 0) return
    call rm_u_fill(out%i1, ov(1), os(1), on(1), g(1:3), 3)
    call rm_u_fill(out%i2, ov(2), os(2), on(2), g(4:6), 3)
    call rm_u_fill(out%theta, ov(3), os(3), on(3), g(7:9), 3)
  end function rm_sections_principal_u
  ! END GENERATED UNCERTAIN PROCEDURES

end module ricemath_sections
