function [out, err] = fem_torsion_constant(nodes, triangles)
    % FEM_TORSION_CONSTANT Result of the C function rm_sections_fem_torsion_constant.
    %
    %   out = ricemath.sections.fem_torsion_constant(nodes, triangles)
    %
    % Inputs:
    %   nodes      N by 2 real matrix of x, y
    %   triangles  M by 3 matrix of node numbers, counted from 1
    % Any single input selects single precision.
    % Output: out, the torsion constant J, length^4.
    % Errors: ricemath:sections:<kind name>; [out, err] returns [] and the details.
    %
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_torsion_constant', nargout, nodes, triangles);
end
