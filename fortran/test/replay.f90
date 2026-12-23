! Replays the cases of the repository fixtures (tests/fixtures/*.tsv) through the C library,
! and checks that bad input gives a status code and does not stop the program.
program replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
  use ricemath_sections
  implicit none
  integer, parameter :: dp = c_double
  integer, parameter :: maxf = 40
  real(dp), parameter :: eps = 2.0_dp**(-52)
  real(dp), parameter :: pi = 3.14159265358979323846_dp
  integer :: fails = 0, rows = 0, errrows = 0

  call replay_sections('../tests/fixtures/sections.tsv')
  call replay_torsion('../tests/fixtures/torsion.tsv')
  call replay_plastic('../tests/fixtures/plastic.tsv')
  call check_errors()
  call check_helpers()
  call check_fem()
  call check_f32()
  call check_formed()

  print '(a,i0,a,i0,a,i0,a)', 'replay: ', rows, ' rows, ', errrows, ' error rows, ', fails, ' failures'
  if (rows < 600 .or. errrows < 1) then
    print '(a)', 'replay: too few rows read'
    error stop 2
  end if
  if (fails > 0) error stop 1
  print '(a)', 'replay: ok'

contains

  subroutine check_formed()
    character(len=500) :: line
    character(len=8) :: precision, shape
    character(len=40) :: path
    integer :: file, unit, ios, case_id, count, i
    integer(c_int32_t) :: status
    real(c_double) :: p(5), expected(6), got(24), scale, epsilon
    real(c_float) :: q(5), small(24)
    type(rm_sections_section) :: section
    type(rm_sections_section_f32) :: section32
    count = 0
    do file = 1, 2
      if (file == 1) then
        path = '../tests/data/fillets.tsv'
      else
        path = '../tests/data/tapered.tsv'
      end if
      open(newunit=unit, file=trim(path), status='old', action='read')
      do
        read(unit, '(a)', iostat=ios) line
        if (ios /= 0) exit
        if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
        read(line, *) precision, shape, case_id, p, expected
        q = real(p, c_float)
        if (trim(precision) == 'f64') then
          if (file == 1) then
            select case (trim(shape))
            case ('channel')
              status = rm_sections_channel_filleted(p(1), p(2), p(3), p(4), p(5), section)
            case ('tee')
              status = rm_sections_tee_filleted(p(1), p(2), p(3), p(4), p(5), section)
            case default
              status = rm_sections_angle_filleted(p(2), p(1), p(3), p(5), section)
            end select
          else if (trim(shape) == 'i') then
            status = rm_sections_i_shape_symmetric_tapered(p(1), p(2), p(3), p(4), p(5), section)
          else
            status = rm_sections_channel_tapered(p(1), p(2), p(3), p(4), p(5), section)
          end if
          got = transfer(section, got)
          epsilon = eps
        else
          if (file == 1) then
            select case (trim(shape))
            case ('channel')
              status = rm_sections_channel_filleted_f32(q(1), q(2), q(3), q(4), q(5), section32)
            case ('tee')
              status = rm_sections_tee_filleted_f32(q(1), q(2), q(3), q(4), q(5), section32)
            case default
              status = rm_sections_angle_filleted_f32(q(2), q(1), q(3), q(5), section32)
            end select
          else if (trim(shape) == 'i') then
            status = rm_sections_i_shape_symmetric_tapered_f32(q(1), q(2), q(3), q(4), q(5), section32)
          else
            status = rm_sections_channel_tapered_f32(q(1), q(2), q(3), q(4), q(5), section32)
          end if
          small = transfer(section32, small)
          got = real(small, c_double)
          epsilon = 2.0_dp**(-23)
        end if
        if (status /= 0) call fail('formed reference rejected')
        do i = 1, 6
          scale = abs(expected(i))
          if (i == 6) scale = got(4) + got(5)
          if (.not. (abs(got(i)-expected(i)) <= 128*epsilon*scale)) call fail('formed reference tolerance')
        end do
        count = count + 1
      end do
      close(unit)
    end do
    if (count /= 70) call fail('formed reference row count')
  end subroutine check_formed

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    fails = fails + 1
    if (fails <= 30) print '(a)', 'FAIL ' // msg
  end subroutine fail

  subroutine split_tabs(line, f, n)
    character(len=*), intent(in) :: line
    character(len=:), allocatable, intent(out) :: f(:)
    integer, intent(out) :: n
    integer :: i, start, k, last
    allocate (character(len=len(line)) :: f(maxf))
    n = 0
    start = 1
    last = len_trim(line)
    do i = 1, last + 1
      if (i > last) then
        k = i - start
      else if (line(i:i) == achar(9)) then
        k = i - start
      else
        cycle
      end if
      n = n + 1
      f(n) = ' '
      if (k > 0) f(n)(1:k) = line(start:i - 1)
      start = i + 1
    end do
  end subroutine split_tabs

  ! Read a list "a,b,c" into an array.
  subroutine read_list(s, v, n)
    character(len=*), intent(in) :: s
    real(dp), allocatable, intent(out) :: v(:)
    integer, intent(out) :: n
    integer :: i
    n = 1
    do i = 1, len_trim(s)
      if (s(i:i) == ',') n = n + 1
    end do
    allocate (v(n))
    read (s, *) v
  end subroutine read_list

  real(dp) function num(s)
    character(len=*), intent(in) :: s
    read (s, *) num
  end function num

  integer function expected_kind(s)
    character(len=*), intent(in) :: s
    if (index(s, 'InvalidInput') == 1) then
      expected_kind = RM_SECTIONS_INVALID_INPUT
    else if (index(s, 'TooFewVertices') == 1) then
      expected_kind = RM_SECTIONS_TOO_FEW_VERTICES
    else if (index(s, 'ZeroArea') == 1) then
      expected_kind = RM_SECTIONS_ZERO_AREA
    else if (index(s, 'OutOfRange') == 1) then
      expected_kind = RM_SECTIONS_OUT_OF_RANGE
    else
      expected_kind = -1
    end if
  end function expected_kind

  subroutine near(label, y, o, tol)
    character(len=*), intent(in) :: label
    real(dp), intent(in) :: y, o, tol
    if (ieee_is_nan(y) .or. .not. abs(y - o) <= tol) then
      call fail(label // ': got a different value')
    end if
  end subroutine near

  subroutine replay_sections(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=:), allocatable :: f(:)
    integer :: u, ios, n, np, i
    character(len=60) :: label
    integer(c_int32_t) :: st
    real(dp), allocatable :: p(:)
    type(rm_sections_section) :: s
    real(dp) :: o(24), k, d
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:4) == 'item') cycle
      call split_tabs(line, f, n)
      if (n < 30) cycle
      rows = rows + 1
      label = trim(f(2))
      call read_list(f(3), p, np)
      s = rm_sections_section(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
      s%area = -12345.0_dp
      st = call_section(trim(f(1)), p, np, s)
      if (trim(f(5)) /= '-') then
        errrows = errrows + 1
        if (rm_kind(st) /= expected_kind(trim(f(5)))) then
          call fail(label // ': expected ' // trim(f(5)) // ', got ' // rm_kind_name(st))
        end if
        if (s%area /= -12345.0_dp) call fail(label // ': output changed on an error')
        cycle
      end if
      if (st /= 0) then
        call fail(label // ': unexpected status ' // rm_kind_name(st))
        cycle
      end if
      do i = 1, 24
        if (trim(f(5 + i)) == '-' .or. trim(f(5 + i)) == '*') then
          o(i) = 0
        else
          o(i) = num(f(5 + i))
        end if
      end do
      k = num(f(30)) * eps
      call near(label // ' area', s%area, o(1), k * abs(o(1)))
      call near(label // ' cx', s%cx, o(2), k * (abs(o(2)) + o(15) + o(16)))
      call near(label // ' cy', s%cy, o(3), k * (abs(o(3)) + o(17) + o(18)))
      call near(label // ' ixx', s%ixx, o(4), k * abs(o(4)))
      call near(label // ' iyy', s%iyy, o(5), k * abs(o(5)))
      call near(label // ' ixy', s%ixy, o(6), k * o(7))
      call near(label // ' polar', s%polar, o(7), k * abs(o(7)))
      call near(label // ' i1', s%i1, o(8), k * abs(o(8)))
      call near(label // ' i2', s%i2, o(9), k * o(8))
      call near(label // ' rx', s%rx, o(11), k * abs(o(11)))
      call near(label // ' ry', s%ry, o(12), k * abs(o(12)))
      call near(label // ' r1', s%r1, o(13), k * abs(o(13)))
      call near(label // ' r2', abs(s%r2**2 - o(14)**2), 0.0_dp, k * o(13)**2)
      call near(label // ' c_left', s%c_left, o(15), k * abs(o(15)))
      call near(label // ' c_right', s%c_right, o(16), k * abs(o(16)))
      call near(label // ' c_bottom', s%c_bottom, o(17), k * abs(o(17)))
      call near(label // ' c_top', s%c_top, o(18), k * abs(o(18)))
      call near(label // ' zx_bottom', s%zx_bottom, o(19), k * abs(o(19)))
      call near(label // ' zx_top', s%zx_top, o(20), k * abs(o(20)))
      call near(label // ' zy_left', s%zy_left, o(21), k * abs(o(21)))
      call near(label // ' zy_right', s%zy_right, o(22), k * abs(o(22)))
      if (trim(f(15)) /= '*') then
        d = s%theta - o(10)
        d = d - pi * anint(d / pi)
        call near(label // ' theta', abs(d), 0.0_dp, k * (1.0_dp + (o(8) + o(9)) / (o(8) - o(9))))
      end if
      if (trim(f(28)) == '-') then
        if (.not. ieee_is_nan(s%zpx)) call fail(label // ': zpx should be NaN')
      else
        call near(label // ' zpx', s%zpx, o(23), k * abs(o(23)))
        call near(label // ' zpy', s%zpy, o(24), k * abs(o(24)))
      end if
    end do
    close (u)
  end subroutine replay_sections

  integer(c_int32_t) function call_section(item, p, np, s) result(st)
    character(len=*), intent(in) :: item
    real(dp), intent(in) :: p(:)
    integer, intent(in) :: np
    type(rm_sections_section), intent(out) :: s
    type(rm_sections_part), allocatable :: parts(:)
    integer :: i
    select case (item)
    case ('rectangle'); st = rm_sections_rectangle(p(1), p(2), s)
    case ('circle'); st = rm_sections_circle(p(1), s)
    case ('hollow_circle'); st = rm_sections_hollow_circle(p(1), p(2), s)
    case ('hollow_rectangle'); st = rm_sections_hollow_rectangle(p(1), p(2), p(3), s)
    case ('ellipse'); st = rm_sections_ellipse(p(1), p(2), s)
    case ('hollow_ellipse'); st = rm_sections_hollow_ellipse(p(1), p(2), p(3), p(4), s)
    case ('triangle'); st = rm_sections_triangle(p(1), p(2), p(3), s)
    case ('trapezoid'); st = rm_sections_trapezoid(p(1), p(2), p(3), s)
    case ('regular_polygon'); st = rm_sections_regular_polygon(int(p(1), c_int32_t), p(2), s)
    case ('circular_sector'); st = rm_sections_circular_sector(p(1), p(2), s)
    case ('circular_segment'); st = rm_sections_circular_segment(p(1), p(2), s)
    case ('semicircle'); st = rm_sections_semicircle(p(1), s)
    case ('i_shape'); st = rm_sections_i_shape(p(1), p(2), p(3), p(4), p(5), p(6), s)
    case ('i_shape_symmetric'); st = rm_sections_i_shape_symmetric(p(1), p(2), p(3), p(4), s)
    case ('channel'); st = rm_sections_channel(p(1), p(2), p(3), p(4), s)
    case ('tee'); st = rm_sections_tee(p(1), p(2), p(3), p(4), s)
    case ('angle'); st = rm_sections_angle(p(1), p(2), p(3), s)
    case ('angle_equal'); st = rm_sections_angle_equal(p(1), p(2), s)
    case ('z_shape'); st = rm_sections_z_shape(p(1), p(2), p(3), p(4), s)
    case ('polygon'); st = rm_sections_polygon(p, int(np / 2, c_size_t), s)
    case ('composite')
      allocate (parts(np / 6))
      do i = 1, np / 6
        parts(i)%shape = RM_SECTIONS_SHAPE_RECTANGLE
        parts(i)%params = 0.0_dp
        parts(i)%params(1:2) = p(6 * i - 5:6 * i - 4)
        parts(i)%dx = p(6 * i - 3)
        parts(i)%dy = p(6 * i - 2)
        parts(i)%angle = p(6 * i - 1)
        parts(i)%weight = p(6 * i)
      end do
      st = rm_sections_composite(parts, int(np / 6, c_size_t), s)
    case default
      st = -1
      call fail('unknown item ' // item)
    end select
  end function call_section

  subroutine replay_torsion(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=:), allocatable :: f(:)
    integer :: u, ios, n, np
    character(len=60) :: label
    integer(c_int32_t) :: st
    real(dp), allocatable :: p(:)
    real(dp) :: j, o, k
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:4) == 'item') cycle
      call split_tabs(line, f, n)
      if (n < 7) cycle
      rows = rows + 1
      label = trim(f(2))
      call read_list(f(3), p, np)
      j = -12345.0_dp
      select case (trim(f(1)))
      case ('torsion_circle'); st = rm_sections_torsion_circle(p(1), j)
      case ('torsion_hollow_circle'); st = rm_sections_torsion_hollow_circle(p(1), p(2), j)
      case ('torsion_ellipse'); st = rm_sections_torsion_ellipse(p(1), p(2), j)
      case ('torsion_equilateral_triangle'); st = rm_sections_torsion_equilateral_triangle(p(1), j)
      case ('torsion_rectangle'); st = rm_sections_torsion_rectangle(p(1), p(2), j)
      case ('torsion_thin_wall_closed')
        st = rm_sections_torsion_thin_wall_closed(p(1), p(2:), int((np - 1) / 2, c_size_t), j)
      case ('torsion_thin_wall_open_approx')
        st = rm_sections_torsion_thin_wall_open_approx(p, int(np / 2, c_size_t), j)
      case default
        st = -1
        call fail('unknown item ' // trim(f(1)))
      end select
      if (trim(f(5)) /= '-') then
        errrows = errrows + 1
        if (rm_kind(st) /= expected_kind(trim(f(5)))) call fail(label // ': wrong error kind')
        if (j /= -12345.0_dp) call fail(label // ': output changed on an error')
        cycle
      end if
      if (st /= 0) then
        call fail(label // ': unexpected status')
        cycle
      end if
      o = num(f(6))
      k = num(f(7)) * eps
      call near(label // ' j', j, o, k * abs(o))
    end do
    close (u)
  end subroutine replay_torsion

  subroutine replay_plastic(path)
    character(len=*), intent(in) :: path
    character(len=16384) :: line
    character(len=:), allocatable :: f(:)
    integer :: u, ios, n, np
    character(len=60) :: label
    integer(c_int32_t) :: st
    real(dp), allocatable :: p(:)
    type(rm_sections_plastic) :: z
    real(dp) :: k
    open (newunit=u, file=path, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      call fail('cannot open ' // path)
      return
    end if
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:4) == 'item') cycle
      call split_tabs(line, f, n)
      if (n < 12) cycle
      rows = rows + 1
      label = trim(f(2))
      call read_list(f(3), p, np)
      z = rm_sections_plastic(-12345.0_dp, 0, 0, 0)
      st = rm_sections_polygon_plastic(p, int(np / 2, c_size_t), z)
      if (trim(f(5)) /= '-') then
        errrows = errrows + 1
        if (rm_kind(st) /= expected_kind(trim(f(5)))) call fail(label // ': wrong error kind')
        if (z%zpx /= -12345.0_dp) call fail(label // ': output changed on an error')
        cycle
      end if
      if (st /= 0) then
        call fail(label // ': unexpected status')
        cycle
      end if
      k = num(f(12)) * eps
      call near(label // ' zpx', z%zpx, num(f(6)), k * abs(num(f(6))))
      call near(label // ' zpy', z%zpy, num(f(7)), k * abs(num(f(7))))
      call near(label // ' x_pna', z%x_pna, num(f(8)), k * num(f(10)))
      call near(label // ' y_pna', z%y_pna, num(f(9)), k * num(f(11)))
    end do
    close (u)
  end subroutine replay_plastic

  ! Input that the C library rejects gives a status code, and the program goes on.
  subroutine check_errors()
    type(rm_sections_section) :: s
    type(rm_sections_error_detail) :: d
    type(rm_sections_plastic) :: z
    integer(c_int32_t) :: st
    real(dp) :: xy(4), j
    st = rm_sections_rectangle(-1.0_dp, 1.0_dp, s, d)
    if (rm_kind(st) /= RM_SECTIONS_INVALID_INPUT) call fail('rectangle(-1,1): kind')
    if (rm_position(st) /= 0) call fail('rectangle(-1,1): position')
    if (d%code /= st) call fail('rectangle(-1,1): detail code')
    if (len(rm_detail_reason(d)) == 0) call fail('rectangle(-1,1): detail reason')
    if (rm_kind_name(st) /= 'invalid_input') call fail('kind name: ' // rm_kind_name(st))
    st = rm_sections_rectangle(0.0_dp, 1.0_dp, s)
    if (st == 0) call fail('rectangle(0,1) must fail')
    xy = [0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp]
    st = rm_sections_polygon(xy, 2_c_size_t, s)
    if (rm_kind(st) /= RM_SECTIONS_TOO_FEW_VERTICES) call fail('polygon with 2 vertices')
    st = rm_sections_polygon_plastic(xy, 2_c_size_t, z)
    if (rm_kind(st) /= RM_SECTIONS_TOO_FEW_VERTICES) call fail('plastic polygon with 2 vertices')
    st = rm_sections_torsion_circle(-1.0_dp, j)
    if (st == 0) call fail('torsion_circle(-1) must fail')
    st = rm_sections_circle(1.0_dp, s, d)
    if (st /= 0 .or. d%code /= 0) call fail('circle(1) must succeed with a clean detail')
    errrows = errrows + 1
  end subroutine check_errors

  subroutine check_helpers()
    type(rm_sections_section) :: s
    type(rm_sections_moments) :: m, r, t
    type(rm_sections_principal) :: pr
    integer(c_int32_t) :: st
    real(dp) :: tol
    tol = 64.0_dp * eps
    if (len(rm_version()) == 0) call fail('version is empty')
    st = rm_sections_rectangle(3.0_dp, 1.0_dp, s)
    m = rm_sections_moments(s%ixx, s%iyy, s%ixy)
    ! Shift: ixx + area * dy^2 (parallel axis theorem).
    st = rm_sections_shift(m%ixx, m%iyy, m%ixy, s%area, 0.5_dp, 2.0_dp, t)
    if (st /= 0) call fail('shift status')
    call near('shift ixx', t%ixx, m%ixx + s%area * 4.0_dp, tol * t%ixx)
    call near('shift iyy', t%iyy, m%iyy + s%area * 0.25_dp, tol * t%iyy)
    ! A quarter turn swaps the two moments.
    st = rm_sections_rotate(m%ixx, m%iyy, m%ixy, pi / 2, r)
    if (st /= 0) call fail('rotate status')
    call near('rotate ixx', r%ixx, m%iyy, 1.0e-12_dp * m%iyy)
    call near('rotate iyy', r%iyy, m%ixx, 1.0e-12_dp * m%iyy)
    st = rm_sections_principal(m%ixx, m%iyy, m%ixy, pr)
    if (st /= 0) call fail('principal status')
    call near('principal i1', pr%i1, s%i1, tol * s%i1)
    call near('principal i2', pr%i2, s%i2, tol * s%i1)
    ! A code decodes the same way on any call.
    if (rm_position(5_c_int32_t + 256_c_int32_t * 3_c_int32_t) /= 2) call fail('position decode')
    if (rm_kind(5_c_int32_t + 256_c_int32_t * 3_c_int32_t) /= RM_SECTIONS_NULL_POINTER) then
      call fail('kind decode')
    end if
  end subroutine check_helpers

  ! Two triangles that make a unit square; the torsion constant must be positive.
  subroutine check_fem()
    real(dp) :: nodes(8), j, c(2)
    integer(c_size_t) :: tri(6)
    type(rm_sections_shear_areas) :: a
    integer(c_int32_t) :: st
    nodes = [0.0_dp, 0.0_dp, 1.0_dp, 0.0_dp, 1.0_dp, 1.0_dp, 0.0_dp, 1.0_dp]
    tri = [0_c_size_t, 1_c_size_t, 2_c_size_t, 0_c_size_t, 2_c_size_t, 3_c_size_t]
    st = rm_sections_fem_torsion_constant(nodes, 4_c_size_t, tri, 2_c_size_t, j)
    if (st /= 0 .or. .not. (j > 0.0_dp)) call fail('fem torsion constant')
    st = rm_sections_fem_shear_centre(nodes, 4_c_size_t, tri, 2_c_size_t, c)
    if (st /= 0) call fail('fem shear centre')
    st = rm_sections_fem_shear_areas_pilkey(nodes, 4_c_size_t, tri, 2_c_size_t, 0.3_dp, a)
    if (st /= 0) call fail('fem shear areas')
    ! A triangle that uses a node that does not exist is refused.
    tri(3) = 9_c_size_t
    st = rm_sections_fem_torsion_constant(nodes, 4_c_size_t, tri, 2_c_size_t, j)
    if (st == 0) call fail('fem bad triangle must fail')
  end subroutine check_fem

  subroutine check_f32()
    type(rm_sections_section) :: s
    type(rm_sections_section_f32) :: g
    integer(c_int32_t) :: st
    st = rm_sections_rectangle(3.0_dp, 1.0_dp, s)
    st = rm_sections_rectangle_f32(3.0_c_float, 1.0_c_float, g)
    if (st /= 0) call fail('rectangle_f32 status')
    call near('f32 area', real(g%area, dp), s%area, 1.0e-6_dp * s%area)
    call near('f32 ixx', real(g%ixx, dp), s%ixx, 1.0e-6_dp * s%ixx)
    st = rm_sections_rectangle_f32(-1.0_c_float, 1.0_c_float, g)
    if (rm_kind(st) /= RM_SECTIONS_INVALID_INPUT) call fail('rectangle_f32 bad input')
  end subroutine check_f32

end program replay
