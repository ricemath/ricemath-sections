function [out, err] = torsion_rectangle(width, height)
% TORSION_RECTANGLE Result of the C function rm_sections_torsion_rectangle.
%
%   out = ricemath.sections.torsion_rectangle(width, height)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   width  length
%   height  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('torsion_rectangle', width, height);
  else
    [out, err] = ricemath_sections_call('torsion_rectangle', width, height);
  end
end
