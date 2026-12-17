function [out, err] = fem_torsion_constant(nodes, triangles)
    % FEM_TORSION_CONSTANT Torsion constant J (length^4) of a mesh.
    %   [out, err] = ricemath.sections.fem_torsion_constant(nodes, triangles)
    % nodes is N by 2 (x, y); triangles is M by 3 (node numbers from 1).
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_torsion_constant', nargout, nodes, triangles);
end
