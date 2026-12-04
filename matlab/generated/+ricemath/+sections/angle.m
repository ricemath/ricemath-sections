function out = angle(leg_x, leg_y, thickness)
% ANGLE Properties of the angle (C library rm_sections_angle).
%
%   out = ricemath.sections.angle(leg_x, leg_y, thickness)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   leg_x  length
%   leg_y  length
%   thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('angle', leg_x, leg_y, thickness);
end
