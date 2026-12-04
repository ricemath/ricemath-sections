function out = principal(ixx, iyy, ixy)
% PRINCIPAL Properties of the principal (C library rm_sections_principal).
%
%   out = ricemath.sections.principal(ixx, iyy, ixy)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   ixx  length^4
%   iyy  length^4
%   ixy  length^4
% Output: struct out with the fields of the C result, each the input shape:
%   i1, i2, theta
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('principal', ixx, iyy, ixy);
end
