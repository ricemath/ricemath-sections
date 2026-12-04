function out = shift(ixx, iyy, ixy, area, dx, dy)
% SHIFT Properties of the shift (C library rm_sections_shift).
%
%   out = ricemath.sections.shift(ixx, iyy, ixy, area, dx, dy)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   ixx  length^4
%   iyy  length^4
%   ixy  length^4
%   area  length^2
%   dx  length
%   dy  length
% Output: struct out with the fields of the C result, each the input shape:
%   ixx, iyy, ixy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('shift', ixx, iyy, ixy, area, dx, dy);
end
