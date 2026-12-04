function out = torsion_ellipse(width, height)
% TORSION_ELLIPSE Properties of the torsion ellipse (C library rm_sections_torsion_ellipse).
%
%   out = ricemath.sections.torsion_ellipse(width, height)
%
% Inputs (real arrays; scalars broadcast, the shape of the array input is kept; single gives single):
%   width  length
%   height  length
% Output: out, the result, same shape as the inputs.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('torsion_ellipse', width, height);
end
