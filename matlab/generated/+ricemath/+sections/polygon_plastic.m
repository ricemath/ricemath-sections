function [out, err] = polygon_plastic(xy)
% POLYGON_PLASTIC Result of the C function rm_sections_polygon_plastic.
%
%   out = ricemath.sections.polygon_plastic(xy)
%
% Inputs: real vectors of interleaved pairs; other arguments are scalars.
%   xy  length
% Slice pairs: xy = [x1 y1 x2 y2 ...], segments = [length1 thickness1 ...].
% Row and column vectors are accepted, including empty vectors.
% Any single input selects single precision. Output fields are scalars.
% Output: struct out with the fields of the C result, each a scalar:
%   zpx, zpy, x_pna, y_pna
% Errors: ricemath:sections:<kind name>, for example ricemath:sections:invalid_input,
% [out, err] returns [] and error details on a C error; err is [] on success.
%
% Copyright (c) 2026 Kevin J. Rice

  if nargout < 2
    out = ricemath_sections_call('polygon_plastic', xy);
  else
    [out, err] = ricemath_sections_call('polygon_plastic', xy);
  end
end
