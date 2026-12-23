! Test of the uncertain forms: the reference table, the plain call, near_limit, errors, bad std_dev.
! Run from the fortran/ directory; the reference table is ../tests/data/uncertain_reference.tsv.
program uncertain_test
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  integer :: failures = 0, rows = 0

  call replay()
  call plain_call_unchanged()
  call near_limit_note()
  call error_status()
  call bad_std_dev()
  call correlation_matrix()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    stop 1
  end if
  print '(a,i0,a)', 'uncertain: ok, ', rows, ' reference rows'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine check

  logical function close_to(a, b)
    real(c_double), intent(in) :: a, b
    close_to = abs(a - b) <= 1.0e-12_c_double * max(1.0_c_double, abs(b))
  end function close_to

  integer function commas(s)
    character(len=*), intent(in) :: s
    integer :: i
    commas = 0
    do i = 1, len_trim(s)
      if (s(i:i) == ',') commas = commas + 1
    end do
  end function commas

  subroutine replay()
    character(len=2048) :: line
    integer :: u, ios, t1, t2, t3, n, k, ng
    real(c_double) :: x(6), g(6)
    character(len=64) :: fn, outn
    character(len=512) :: path
    u = 20
    path = '../tests/data/uncertain_reference.tsv'
    if (command_argument_count() >= 1) call get_command_argument(1, path)
    open (unit=u, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'open the reference table')
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      t1 = index(line, char(9))
      t2 = t1 + index(line(t1 + 1:), char(9))
      t3 = t2 + index(line(t2 + 1:), char(9))
      fn = line(1:t1 - 1)
      outn = line(t1 + 1:t2 - 1)
      n = 1 + commas(line(t2 + 1:t3 - 1))
      ng = 1 + commas(line(t3 + 1:))
      x = 0.0_c_double
      g = 0.0_c_double
      read (line(t2 + 1:t3 - 1), *) x(1:n)
      read (line(t3 + 1:), *) g(1:ng)
      k = 0
      if (trim(outn) == 'ixx') k = 1
      if (trim(outn) == 'iyy') k = 2
      if (trim(outn) == 'ixy') k = 3
      call one_row(trim(fn), k, n, x, g)
      rows = rows + 1
    end do
    close (u)
  end subroutine replay

  ! Call the uncertain form with std_dev 1 and compare value (bits of the plain call) and gradient.
  subroutine one_row(fn, k, n, x, g)
    character(len=*), intent(in) :: fn
    integer, intent(in) :: k, n
    real(c_double), intent(in) :: x(6), g(6)
    type(measured) :: m(6)
    type(measured_out) :: o
    type(moments_u) :: mo
    type(rm_sections_moments) :: pm
    real(c_double) :: plain, var
    integer(c_int32_t) :: st, sp
    integer :: i
    do i = 1, 6
      m(i) = measured(x(i), 1.0_c_double)
    end do
    plain = 0.0_c_double
    select case (fn)
    case ('torsion_circle')
      st = rm_sections_torsion_circle(m(1), o)
      sp = rm_sections_torsion_circle(x(1), plain)
    case ('torsion_hollow_circle')
      st = rm_sections_torsion_hollow_circle(m(1), m(2), o)
      sp = rm_sections_torsion_hollow_circle(x(1), x(2), plain)
    case ('torsion_ellipse')
      st = rm_sections_torsion_ellipse(m(1), m(2), o)
      sp = rm_sections_torsion_ellipse(x(1), x(2), plain)
    case ('torsion_equilateral_triangle')
      st = rm_sections_torsion_equilateral_triangle(m(1), o)
      sp = rm_sections_torsion_equilateral_triangle(x(1), plain)
    case ('torsion_rectangle')
      st = rm_sections_torsion_rectangle(m(1), m(2), o)
      sp = rm_sections_torsion_rectangle(x(1), x(2), plain)
    case ('shift')
      st = rm_sections_shift(m(1), m(2), m(3), m(4), m(5), m(6), mo)
      sp = rm_sections_shift(x(1), x(2), x(3), x(4), x(5), x(6), pm)
    case ('rotate')
      st = rm_sections_rotate(m(1), m(2), m(3), m(4), mo)
      sp = rm_sections_rotate(x(1), x(2), x(3), x(4), pm)
    case default
      call check(.false., 'unknown function ' // fn)
      return
    end select
    call check(st == 0 .and. sp == 0, fn // ' status')
    if (st /= 0 .or. sp /= 0) return
    if (k == 1) then
      o = mo%ixx
      plain = pm%ixx
    else if (k == 2) then
      o = mo%iyy
      plain = pm%iyy
    else if (k == 3) then
      o = mo%ixy
      plain = pm%ixy
    end if
    call check(transfer(o%value, 1_c_int64_t) == transfer(plain, 1_c_int64_t), fn // ' value bits')
    call check(o%n_grad == n, fn // ' gradient length')
    do i = 1, n
      call check(close_to(o%grad(i), g(i)), fn // ' gradient')
    end do
    var = sum(g(1:n)**2)
    call check(abs(o%std_dev - sqrt(var)) <= 1.0e-12_c_double * max(1.0_c_double, sqrt(var)), fn // ' std_dev')
  end subroutine one_row

  subroutine plain_call_unchanged()
    real(c_double) :: j
    integer(c_int32_t) :: st
    st = rm_sections_torsion_circle(10.0_c_double, j)
    call check(st == 0 .and. close_to(j, acos(-1.0_c_double) * 10.0_c_double**4 / 32.0_c_double), 'plain torsion_circle')
  end subroutine plain_call_unchanged

  subroutine near_limit_note()
    type(measured_out) :: o
    integer(c_int32_t) :: st
    ! thickness 4.9 with std_dev 0.1: 4.9 + 2 * 0.1 passes d / 2 = 5.
    st = rm_sections_torsion_hollow_circle(measured(10.0_c_double, 0.0_c_double), &
                                           measured(4.9_c_double, 0.1_c_double), o)
    call check(st == 0, 'near_limit gives status 0')
    call check(rm_note_kind(o%note) == RM_NOTE_NEAR_LIMIT, 'near_limit kind')
    call check(rm_note_input(o%note) == 1, 'near_limit names the thickness')
    call check(len(rm_note_text(o%note)) > 0, 'note text')
    call check(o%std_dev > 0.0_c_double, 'near_limit gives a std_dev')
    st = rm_sections_torsion_circle(measured(10.0_c_double, 0.0_c_double), o)
    call check(st == 0 .and. o%note == 0 .and. o%std_dev == 0.0_c_double, 'exact input, no note, std_dev 0')
  end subroutine near_limit_note

  subroutine error_status()
    type(measured_out) :: o
    type(rm_sections_error_detail) :: d
    integer(c_int32_t) :: st, sp
    real(c_double) :: j
    st = rm_sections_torsion_circle(measured(0.0_c_double, 0.1_c_double), o, d)
    sp = rm_sections_torsion_circle(0.0_c_double, j)
    call check(st /= 0 .and. st == sp, 'a nominal value outside the range is the error of the plain call')
    call check(len(rm_detail_reason(d)) > 0, 'the error has a reason')
  end subroutine error_status

  subroutine bad_std_dev()
    type(measured_out) :: o
    type(rm_sections_error_detail) :: d
    integer(c_int32_t) :: st
    real(c_double) :: z
    z = 0.0_c_double
    st = rm_sections_torsion_circle(measured(10.0_c_double, -1.0_c_double), o, d)
    call check(st /= 0, 'negative std_dev is an error')
    call check(index(rm_detail_reason(d), 'std_dev') > 0, 'the error names std_dev')
    st = rm_sections_torsion_circle(measured(10.0_c_double, z / z), o)
    call check(st /= 0, 'NaN std_dev is an error')
  end subroutine bad_std_dev

  subroutine correlation_matrix()
    type(measured_out) :: a, b
    real(c_double) :: r(2, 2)
    integer(c_int32_t) :: st
    ! Fully correlated width and height: std_dev is the sum of the two terms, not the root of the squares.
    r = 1.0_c_double
    st = rm_sections_torsion_rectangle(measured(6.0_c_double, 0.1_c_double), measured(4.0_c_double, 0.1_c_double), a)
    st = st + rm_sections_torsion_rectangle(measured(6.0_c_double, 0.1_c_double), &
                                            measured(4.0_c_double, 0.1_c_double), b, corr=r)
    call check(st == 0 .and. b%std_dev > a%std_dev, 'a correlation matrix changes std_dev')
    call check(close_to(b%std_dev, 0.1_c_double * abs(b%grad(1) + b%grad(2))), 'full correlation sum')
  end subroutine correlation_matrix

end program uncertain_test
