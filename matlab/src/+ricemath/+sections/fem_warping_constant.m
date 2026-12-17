function [out, err] = fem_warping_constant(nodes, triangles)
    % FEM_WARPING_CONSTANT Result of the C function rm_sections_fem_warping_constant.
    %
    %   out = ricemath.sections.fem_warping_constant(nodes, triangles)
    %
    % Inputs:
    %   nodes      N by 2 real matrix of x, y
    %   triangles  M by 3 matrix of node numbers, counted from 1
    % Any single input selects single precision.
    % Output: out, the warping constant Cw, length^6.
    % Errors: ricemath:sections:<kind name>; [out, err] returns [] and the details.
    %
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_warping_constant', nargout, nodes, triangles);
end
