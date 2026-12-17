function [out, err] = fem_shear_centre(nodes, triangles)
    % FEM_SHEAR_CENTRE Shear centre [x y] (Trefftz) of a mesh.
    %   [out, err] = ricemath.sections.fem_shear_centre(nodes, triangles)
    % nodes is N by 2 (x, y); triangles is M by 3 (node numbers from 1).
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_shear_centre', nargout, nodes, triangles);
end
