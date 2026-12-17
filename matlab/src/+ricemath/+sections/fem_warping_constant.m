function [out, err] = fem_warping_constant(nodes, triangles)
    % FEM_WARPING_CONSTANT Warping constant Cw (length^6) of a mesh.
    %   [out, err] = ricemath.sections.fem_warping_constant(nodes, triangles)
    % nodes is N by 2 (x, y); triangles is M by 3 (node numbers from 1).
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_warping_constant', nargout, nodes, triangles);
end
