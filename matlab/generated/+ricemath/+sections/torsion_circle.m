function out = torsion_circle(diameter)
% TORSION_CIRCLE Properties of the torsion circle (C library rm_sections_torsion_circle).
%
%   out = ricemath.sections.torsion_circle(diameter)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   diameter  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('torsion_circle', diameter);
end
