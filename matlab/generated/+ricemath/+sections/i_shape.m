function out = i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)
% I_SHAPE Properties of the i shape (C library rm_sections_i_shape).
%
%   out = ricemath.sections.i_shape(depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   depth  length
%   top_width  length
%   top_thickness  length
%   bottom_width  length
%   bottom_thickness  length
%   web_thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('i_shape', depth, top_width, top_thickness, bottom_width, bottom_thickness, web_thickness);
end
