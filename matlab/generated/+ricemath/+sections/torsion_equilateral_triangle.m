function [out, err] = torsion_equilateral_triangle(side)
% TORSION_EQUILATERAL_TRIANGLE Result of the C function rm_sections_torsion_equilateral_triangle.
%
%   out = ricemath.sections.torsion_equilateral_triangle(side)
%
% Inputs (real arrays; scalars broadcast, the array shape is kept; single gives single):
%   side  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('torsion_equilateral_triangle', side);
  else
    [out, err] = ricemath_sections_call('torsion_equilateral_triangle', side);
  end
end
