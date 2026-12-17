! A rectangle 3 wide and 1 high: print its area and moments, then a bad-input code.
program rectangle
  use, intrinsic :: iso_c_binding
  use ricemath_sections
  implicit none
  type(rm_sections_section) :: s
  type(rm_sections_error_detail) :: d
  integer(c_int32_t) :: st

  st = rm_sections_rectangle(3.0_c_double, 1.0_c_double, s)
  if (st /= 0) error stop 'rectangle failed'
  print '(a,f8.4)', 'area = ', s%area
  print '(a,f8.4)', 'ixx  = ', s%ixx
  print '(a,f8.4)', 'iyy  = ', s%iyy

  st = rm_sections_rectangle(-1.0_c_double, 1.0_c_double, s, d)
  print '(a,a)', 'error: ', rm_kind_name(st)
  print '(a,i0)', 'argument position: ', rm_position(st)
  print '(a,a)', 'reason: ', rm_detail_reason(d)
end program rectangle
