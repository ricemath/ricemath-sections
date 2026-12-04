function [out, err] = torsion_circle(diameter)
% TORSION_CIRCLE Result of the C function rm_sections_torsion_circle.
%
%   out = ricemath.sections.torsion_circle(diameter)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   diameter  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('torsion_circle', diameter);
  else
    [out, err] = ricemath_sections_call('torsion_circle', diameter);
  end
end
