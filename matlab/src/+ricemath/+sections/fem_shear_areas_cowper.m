function [out, err] = fem_shear_areas_cowper(nodes, triangles, poisson_ratio)
    % FEM_SHEAR_AREAS_COWPER Result of the C function rm_sections_fem_shear_areas_cowper.
    %
    %   out = ricemath.sections.fem_shear_areas_cowper(nodes, triangles, poisson_ratio)
    %
    % Inputs:
    %   nodes      N by 2 real matrix of x, y
    %   triangles  M by 3 matrix of node numbers, counted from 1
    %   poisson_ratio  real scalar, -1 < value <= 0.5
    % Any single input selects single precision.
    % Output: out, struct with asy, asz (length^2) and ky, kz.
    % Errors: ricemath:sections:<kind name>; [out, err] returns [] and the details.
    %
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_shear_areas_cowper', nargout, ...
                                        nodes, triangles, poisson_ratio);
end
