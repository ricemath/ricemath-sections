function [out, err] = circular_segment(radius, half_angle)
% CIRCULAR_SEGMENT Result of the C function rm_sections_circular_segment.
%
%   out = ricemath.sections.circular_segment(radius, half_angle)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   radius  length
%   half_angle  radians
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('circular_segment', radius, half_angle);
  else
    [out, err] = ricemath_sections_call('circular_segment', radius, half_angle);
  end
end
