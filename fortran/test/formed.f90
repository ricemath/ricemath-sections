! Given independent references, the C interfaces meet the Rust tolerance.
program formed
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  integer, parameter :: dp = c_double
  real(dp), parameter :: eps = 2.0_dp**(-52)
  integer :: fails = 0
  call check_formed()
  if (fails /= 0) error stop 1
  print '(a)', 'formed: 70 reference rows pass'
contains
  subroutine fail(message)
    character(len=*), intent(in) :: message
    print '(a)', message
    fails = fails + 1
  end subroutine fail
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
    status = rm_sections_channel_filleted( &
        10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, -1.0_c_double, section)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_tee_filleted( &
        10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, -1.0_c_double, section)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_angle_filleted( &
        6.0_c_double, 10.0_c_double, 1.0_c_double, -1.0_c_double, section)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_i_shape_symmetric_tapered( &
        10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, -1.0_c_double, section)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_channel_tapered( &
        10.0_c_double, 6.0_c_double, 1.0_c_double, 0.5_c_double, -1.0_c_double, section)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_channel_filleted_f32( &
        10.0_c_float, 6.0_c_float, 1.0_c_float, 0.5_c_float, -1.0_c_float, section32)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_tee_filleted_f32( &
        10.0_c_float, 6.0_c_float, 1.0_c_float, 0.5_c_float, -1.0_c_float, section32)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_angle_filleted_f32( &
        6.0_c_float, 10.0_c_float, 1.0_c_float, -1.0_c_float, section32)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_i_shape_symmetric_tapered_f32( &
        10.0_c_float, 6.0_c_float, 1.0_c_float, 0.5_c_float, -1.0_c_float, section32)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    status = rm_sections_channel_tapered_f32( &
        10.0_c_float, 6.0_c_float, 1.0_c_float, 0.5_c_float, -1.0_c_float, section32)
    if (iand(status, 255_c_int32_t) /= RM_SECTIONS_INVALID_INPUT) call fail('negative root or slope accepted')
    if (count /= 70) call fail('formed reference row count')
  end subroutine check_formed

end program formed
