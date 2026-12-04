function out = torsion_thin_wall_closed(enclosed_area, segments)
% TORSION_THIN_WALL_CLOSED Result of the C function rm_sections_torsion_thin_wall_closed.
%
%   out = ricemath.sections.torsion_thin_wall_closed(enclosed_area, segments)
%
% Inputs: real vectors of interleaved pairs; other arguments are scalars.
%   enclosed_area  length^2
%   segments  length
% Slice pairs: xy = [x1 y1 x2 y2 ...], segments = [length1 thickness1 ...].
% Row and column vectors are accepted, including empty vectors.
% Any single input selects single precision. Output fields are scalars.
% Output: out, the result, scalar.
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% with the error detail text of the C library.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('torsion_thin_wall_closed', enclosed_area, segments);
end
