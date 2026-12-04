function [out, err] = composite(parts)
% COMPOSITE Result of the C function rm_sections_composite.
%
%   out = ricemath.sections.composite(parts)
%
% Input: a real row or column vector of packed parts.
%   parts  packed parts (see below)
% Row and column vectors are accepted, including empty vectors.
% Any single input selects single precision. Output fields are scalars.
% Each part: [shape params(1:6) dx dy angle weight] (11 values).
% Shape codes and parameter order follow capi/include/ricemath_sections.h.
% Unused parameters are zero; angles are radians, weight is dimensionless.
% Output: struct out with the fields of the C result, each a scalar:
%   area, cx, cy, ixx, iyy, ixy, polar, i1, i2, theta, rx, ry, r1, r2, c_left, c_right, c_bottom, c_top, zx_bottom, zx_top, zy_left, zy_right, zpx, zpy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('composite', parts);
  else
    [out, err] = ricemath_sections_call('composite', parts);
  end
end
