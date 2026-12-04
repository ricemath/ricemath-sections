function [out, err] = principal(ixx, iyy, ixy)
% PRINCIPAL Result of the C function rm_sections_principal.
%
%   out = ricemath.sections.principal(ixx, iyy, ixy)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   ixx  length^4
%   iyy  length^4
%   ixy  length^4
% Output: struct out with the fields of the C result, each the input shape:
%   i1, i2, theta
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('principal', ixx, iyy, ixy);
  else
    [out, err] = ricemath_sections_call('principal', ixx, iyy, ixy);
  end
end
