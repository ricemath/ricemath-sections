function [out, err] = rotate(ixx, iyy, ixy, angle)
% ROTATE Result of the C function rm_sections_rotate.
%
%   out = ricemath.sections.rotate(ixx, iyy, ixy, angle)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   ixx  length^4
%   iyy  length^4
%   ixy  length^4
%   angle  radians
% Output: struct out with the fields of the C result, each the input shape:
%   ixx, iyy, ixy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('rotate', ixx, iyy, ixy, angle);
  else
    [out, err] = ricemath_sections_call('rotate', ixx, iyy, ixy, angle);
  end
end
