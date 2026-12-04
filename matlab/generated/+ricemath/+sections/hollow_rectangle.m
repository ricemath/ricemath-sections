function [out, err] = hollow_rectangle(width, height, thickness)
% HOLLOW_RECTANGLE Result of the C function rm_sections_hollow_rectangle.
%
%   out = ricemath.sections.hollow_rectangle(width, height, thickness)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   width  length
%   height  length
%   thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('hollow_rectangle', width, height, thickness);
  else
    [out, err] = ricemath_sections_call('hollow_rectangle', width, height, thickness);
  end
end
