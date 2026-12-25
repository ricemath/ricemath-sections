! Test of the uncertain principal form: rm_sections_principal_u against the reference gradients.
! Run from the fortran/ directory, or pass the path of the reference table as the first argument.
! Given tests/data/uncertain_principal_reference.tsv, when each row is replayed through
! rm_sections_principal_u with zero standard deviations, then the value has the bits of the plain
! call and the gradient of the named output agrees with the reference.
program principal_u_test
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  integer :: failures = 0, rows = 0

  call replay()
  if (failures /= 0) then
    print '(a,i0,a)', 'FAILED: ', failures, ' checks'
    stop 1
  end if
  print '(a,i0,a)', 'principal_u: ok, ', rows, ' reference rows'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', what
    end if
  end subroutine check

  subroutine replay()
    character(len=2048) :: line
    character(len=512) :: path
    character(len=64) :: fn, outn
    integer :: u, ios, t1, t2, t3, st
    real(c_double) :: x(3), gref(3), plain_value
    type(measured) :: ia, ib, ic
    type(principal_u) :: ou
    type(rm_sections_principal) :: pl

    u = 20
    path = '../tests/data/uncertain_principal_reference.tsv'
    if (command_argument_count() >= 1) call get_command_argument(1, path)
    open (unit=u, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'open the principal reference table')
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
      x = 0.0_c_double
      gref = 0.0_c_double
      read (line(t2 + 1:t3 - 1), *) x
      read (line(t3 + 1:), *) gref
      if (trim(fn) /= 'principal') cycle

      ia = measured(x(1), 0.0_c_double)
      ib = measured(x(2), 0.0_c_double)
      ic = measured(x(3), 0.0_c_double)
      st = rm_sections_principal_u(ia, ib, ic, ou)
      call check(st == 0, 'principal_u status: ' // trim(outn))
      st = rm_sections_principal(x(1), x(2), x(3), pl)
      call check(st == 0, 'principal plain status: ' // trim(outn))
      rows = rows + 1

      select case (trim(outn))
      case ('i1')
        plain_value = pl%i1
        call check(ou%i1%value == plain_value, 'i1 value bits: ' // trim(line(1:20)))
        call check(ou%i1%n_grad == 3, 'i1 gradient count')
        call grad_close(ou%i1, gref, 'i1 gradient')
      case ('i2')
        plain_value = pl%i2
        call check(ou%i2%value == plain_value, 'i2 value bits: ' // trim(line(1:20)))
        call check(ou%i2%n_grad == 3, 'i2 gradient count')
        call grad_close(ou%i2, gref, 'i2 gradient')
      case ('theta')
        plain_value = pl%theta
        call check(ou%theta%value == plain_value, 'theta value bits: ' // trim(line(1:20)))
        call check(ou%theta%n_grad == 3, 'theta gradient count')
        call grad_close(ou%theta, gref, 'theta gradient')
      case default
        call check(.false., 'unknown output name: ' // trim(outn))
      end select
    end do
    close (u)
  end subroutine replay

  subroutine grad_close(o, gref, what)
    type(measured_out), intent(in) :: o
    real(c_double), intent(in) :: gref(3)
    character(len=*), intent(in) :: what
    integer :: j
    do j = 1, 3
      call check(abs(o%grad(j) - gref(j)) <= 1.0e-12_c_double * max(1.0_c_double, abs(gref(j))), &
                 what // ' component ' // achar(48 + j))
    end do
  end subroutine grad_close

end program principal_u_test
