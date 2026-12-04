function out = circular_segment(radius, half_angle)
% CIRCULAR_SEGMENT Properties of the circular segment (C library rm_sections_circular_segment).
%
%   out = ricemath.sections.circular_segment(radius, half_angle)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   radius  length
%   half_angle  radians
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('circular_segment', radius, half_angle);
end
