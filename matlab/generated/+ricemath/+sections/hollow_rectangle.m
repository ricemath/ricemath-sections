function out = hollow_rectangle(width, height, thickness)
% HOLLOW_RECTANGLE Properties of the hollow rectangle (C library rm_sections_hollow_rectangle).
%
%   out = ricemath.sections.hollow_rectangle(width, height, thickness)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   width  length
%   height  length
%   thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('hollow_rectangle', width, height, thickness);
end
