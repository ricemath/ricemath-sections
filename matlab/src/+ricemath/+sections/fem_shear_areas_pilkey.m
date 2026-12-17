function [out, err] = fem_shear_areas_pilkey(nodes, triangles, poisson_ratio)
    % FEM_SHEAR_AREAS_PILKEY Shear areas, energy method: asy asz ky kz of a mesh.
    %   [out, err] = ricemath.sections.fem_shear_areas_pilkey(nodes, triangles, poisson_ratio)
    % nodes is N by 2 (x, y); triangles is M by 3 (node numbers from 1).
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_sections_call('fem_shear_areas_pilkey', nargout, ...
                                        nodes, triangles, poisson_ratio);
end
