function [out, err] = hollow_circle(diameter, thickness)
% HOLLOW_CIRCLE Result of the C function rm_sections_hollow_circle.
%
%   out = ricemath.sections.hollow_circle(diameter, thickness)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   diameter  length
%   thickness  length
% Output: struct out with the fields of the C result, each the input shape:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('hollow_circle', diameter, thickness);
  else
    [out, err] = ricemath_sections_call('hollow_circle', diameter, thickness);
  end
end
