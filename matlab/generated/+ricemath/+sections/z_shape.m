function [out, err] = z_shape(depth, flange_width, flange_thickness, web_thickness)
% Z_SHAPE Result of the C function rm_sections_z_shape.
%
%   out = ricemath.sections.z_shape(depth, flange_width, flange_thickness, web_thickness)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   depth  length
%   flange_width  length
%   flange_thickness  length
%   web_thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('z_shape', depth, flange_width, flange_thickness, web_thickness);
  else
    [out, err] = ricemath_sections_call('z_shape', depth, flange_width, flange_thickness, web_thickness);
  end
end
