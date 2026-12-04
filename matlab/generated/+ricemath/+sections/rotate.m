function out = rotate(ixx, iyy, ixy, angle)
% ROTATE Properties of the rotate (C library rm_sections_rotate).
%
%   out = ricemath.sections.rotate(ixx, iyy, ixy, angle)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   ixx  length^4
%   iyy  length^4
%   ixy  length^4
%   angle  radians
% Output: struct out with the fields of the C result, each the input shape:
%   ixx, iyy, ixy
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('rotate', ixx, iyy, ixy, angle);
end
