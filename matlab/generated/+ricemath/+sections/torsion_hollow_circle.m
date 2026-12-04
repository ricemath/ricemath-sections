function out = torsion_hollow_circle(diameter, thickness)
% TORSION_HOLLOW_CIRCLE Properties of the torsion hollow circle (C library rm_sections_torsion_hollow_circle).
%
%   out = ricemath.sections.torsion_hollow_circle(diameter, thickness)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   diameter  length
%   thickness  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('torsion_hollow_circle', diameter, thickness);
end
