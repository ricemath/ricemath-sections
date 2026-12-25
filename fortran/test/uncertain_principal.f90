! Test of the uncertain form of principal: replay of tests/data/uncertain_principal_reference.tsv,
! the plain call, and one invalid input. Run from the repository root with the path as argument.
program uncertain_principal_test
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  integer :: failures = 0, rows = 0

  call replay()
  call invalid_input()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    stop 1
  end if
  print '(a,i0,a)', 'uncertain principal: ok, ', rows, ' reference rows'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine check

  ! The tolerance of tests/uncertain_principal.rs: 1e-9 of the larger of 1 and the reference.
  logical function agree(a, b)
    real(c_double), intent(in) :: a, b
    agree = abs(a - b) <= 1.0e-9_c_double * max(1.0_c_double, abs(b))
  end function agree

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
    character(len=512) :: path
    character(len=16) :: outn
    integer :: u, ios, t1, t2, t3, k, i, j
    real(c_double) :: x(3), g(3), s(3), var, ref
    type(measured) :: m(3)
    type(principal_u) :: o
    type(measured_out) :: mo
    type(rm_sections_principal) :: pl
    integer(c_int32_t) :: st
    path = 'tests/data/uncertain_principal_reference.tsv'
    if (command_argument_count() >= 1) call get_command_argument(1, path)
    open (newunit=u, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'open the reference table')
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. len_trim(line) == 0) cycle
      t1 = index(line, char(9))
      t2 = t1 + index(line(t1 + 1:), char(9))
      t3 = t2 + index(line(t2 + 1:), char(9))
      outn = line(t1 + 1:t2 - 1)
      call check(commas(line(t2 + 1:t3 - 1)) == 2 .and. commas(line(t3 + 1:)) == 2, 'three inputs')
      read (line(t2 + 1:t3 - 1), *) x
      read (line(t3 + 1:), *) g
      s = 0.01_c_double * abs(x)
      do i = 1, 3
        m(i) = measured(x(i), s(i))
      end do
      st = rm_sections_principal_u(m(1), m(2), m(3), o)
      call check(st == 0, 'status')
      if (st /= 0) cycle
      st = rm_sections_principal(x(1), x(2), x(3), pl)
      call check(st == 0 .and. o%i1%value == pl%i1 .and. o%theta%value == pl%theta, 'value is the plain value')
      k = 3
      if (trim(outn) == 'i1') k = 1
      if (trim(outn) == 'i2') k = 2
      select case (k)
      case (1)
        mo = o%i1
      case (2)
        mo = o%i2
      case default
        mo = o%theta
      end select
      var = 0.0_c_double
      do j = 1, 3
        call check(agree(mo%grad(j), g(j)), 'gradient ' // trim(outn))
        var = var + (g(j) * s(j))**2
      end do
      ref = sqrt(var)
      call check(agree(mo%std_dev, ref), 'std_dev ' // trim(outn))
      rows = rows + 1
    end do
    close (u)
  end subroutine replay

  ! An invalid input: ixx is not finite. The caller gets a nonzero status and the detail record is filled.
  subroutine invalid_input()
    type(measured) :: a, b, c
    type(principal_u) :: o
    type(rm_sections_error_detail) :: d
    integer(c_int32_t) :: st
    a = measured(ieee_nan(), 0.1_c_double)
    b = measured(2.0_c_double, 0.1_c_double)
    c = measured(0.5_c_double, 0.1_c_double)
    st = rm_sections_principal_u(a, b, c, o, d)
    call check(st /= 0, 'invalid input gives a nonzero status')
  end subroutine invalid_input

  real(c_double) function ieee_nan()
    use, intrinsic :: ieee_arithmetic
    ieee_nan = ieee_value(1.0_c_double, ieee_quiet_nan)
  end function ieee_nan

end program uncertain_principal_test
