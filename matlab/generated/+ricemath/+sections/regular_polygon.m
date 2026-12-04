function out = regular_polygon(sides, circumradius)
% REGULAR_POLYGON Properties of the regular polygon (C library rm_sections_regular_polygon).
%
%   out = ricemath.sections.regular_polygon(sides, circumradius)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   sides  count
%   circumradius  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('regular_polygon', sides, circumradius);
end
