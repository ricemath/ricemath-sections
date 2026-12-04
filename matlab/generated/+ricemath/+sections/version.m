function out = version()
% VERSION Version text of the C library (rm_sections_version).
%
%   out = ricemath.sections.version()
%
% Output: out, the version text, equal to the package version of Cargo.toml.
%
% Copyright (c) 2026 Kevin J. Rice

  out = ricemath_sections_call('version', nargout);
end
