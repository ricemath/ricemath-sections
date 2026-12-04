function out = torsion_rectangle(width, height)
% TORSION_RECTANGLE Properties of the torsion rectangle (C library rm_sections_torsion_rectangle).
%
%   out = ricemath.sections.torsion_rectangle(width, height)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   width  length
%   height  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('torsion_rectangle', width, height);
end
