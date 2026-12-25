! Page test: runs the examples of fortran/README.md and checks the printed numbers.
! Given the examples of the page, when they run, then each result has the value that the page prints.
program page_test
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  integer, parameter :: dp = c_double
  real(dp), parameter :: pi = 3.14159265358979323846_dp
  integer :: failures = 0

  call example_shape()
  call example_torsion()
  call example_transform()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    stop 1
  end if
  print '(a)', 'page: ok'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine check

  logical function near(a, b)
    real(dp), intent(in) :: a, b
    near = abs(a - b) <= 1.0e-9_dp * max(1.0_dp, abs(b))
  end function near

  subroutine example_shape()
    type(rm_sections_section) :: s
    integer(c_int32_t) :: st
    st = rm_sections_rectangle(4.0_dp, 6.0_dp, s)
    print '(a,i0,a,f0.6,a,f0.6)', 'rectangle: status ', st, ' area ', s%area, ' ixx ', s%ixx
    call check(st == 0, 'rectangle status')
    call check(near(s%area, 24.0_dp), 'rectangle area')
    call check(near(s%ixx, 72.0_dp), 'rectangle ixx')
  end subroutine example_shape

  subroutine example_torsion()
    real(dp) :: j
    integer(c_int32_t) :: st
    st = rm_sections_torsion_circle(2.0_dp, j)
    print '(a,i0,a,f0.6)', 'torsion_circle: status ', st, ' j ', j
    call check(st == 0 .and. near(j, pi / 2.0_dp), 'torsion_circle')
    st = rm_sections_torsion_hollow_circle(2.0_dp, 0.5_dp, j)
    print '(a,i0,a,f0.6)', 'torsion_hollow_circle: status ', st, ' j ', j
    call check(st == 0 .and. near(j, pi * (2.0_dp**4 - 1.0_dp**4) / 32.0_dp), 'torsion_hollow_circle')
    st = rm_sections_torsion_ellipse(4.0_dp, 2.0_dp, j)
    print '(a,i0,a,f0.6)', 'torsion_ellipse: status ', st, ' j ', j
    call check(st == 0 .and. near(j, pi * 8.0_dp / 5.0_dp), 'torsion_ellipse')
    st = rm_sections_torsion_equilateral_triangle(2.0_dp, j)
    print '(a,i0,a,f0.6)', 'torsion_equilateral_triangle: status ', st, ' j ', j
    call check(st == 0 .and. near(j, sqrt(3.0_dp) / 80.0_dp * 16.0_dp), 'torsion_equilateral_triangle')
    st = rm_sections_torsion_circle(-1.0_dp, j)
    call check(st /= 0, 'torsion_circle rejects a negative diameter')
  end subroutine example_torsion

  subroutine example_transform()
    type(rm_sections_moments) :: m
    integer(c_int32_t) :: st
    st = rm_sections_shift(10.0_dp, 20.0_dp, 0.0_dp, 4.0_dp, 1.0_dp, 2.0_dp, m)
    print '(a,i0,3(a,f0.6))', 'shift: status ', st, ' ixx ', m%ixx, ' iyy ', m%iyy, ' ixy ', m%ixy
    call check(st == 0, 'shift status')
    call check(near(m%ixx, 26.0_dp) .and. near(m%iyy, 24.0_dp) .and. near(m%ixy, 8.0_dp), 'shift values')
    st = rm_sections_rotate(10.0_dp, 20.0_dp, 0.0_dp, pi / 2.0_dp, m)
    print '(a,i0,3(a,f0.6))', 'rotate: status ', st, ' ixx ', m%ixx, ' iyy ', m%iyy, ' ixy ', abs(m%ixy)
    call check(st == 0, 'rotate status')
    call check(near(m%ixx, 20.0_dp) .and. near(m%iyy, 10.0_dp) .and. abs(m%ixy) < 1.0e-9_dp, 'rotate values')
  end subroutine example_transform

end program page_test
