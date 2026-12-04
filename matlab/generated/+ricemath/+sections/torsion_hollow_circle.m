function [out, err] = torsion_hollow_circle(diameter, thickness)
% TORSION_HOLLOW_CIRCLE Result of the C function rm_sections_torsion_hollow_circle.
%
%   out = ricemath.sections.torsion_hollow_circle(diameter, thickness)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   diameter  length
%   thickness  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('torsion_hollow_circle', diameter, thickness);
  else
    [out, err] = ricemath_sections_call('torsion_hollow_circle', diameter, thickness);
  end
end
