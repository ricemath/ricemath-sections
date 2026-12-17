function [out, err] = fem_shear_centre(nodes, triangles)
    % FEM_SHEAR_CENTRE Result of the C function rm_sections_fem_shear_centre.
    %
    %   out = ricemath.sections.fem_shear_centre(nodes, triangles)
    %
    % Inputs:
    %   nodes      N by 2 real matrix of x, y
    %   triangles  M by 3 matrix of node numbers, counted from 1
    % Any single input selects single precision.
    % Output: out, the shear centre [x y] (Trefftz), length.
    % Errors: ricemath:sections:<kind name>; [out, err] returns [] and the details.
    %
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_shear_centre', nargout, nodes, triangles);
end
