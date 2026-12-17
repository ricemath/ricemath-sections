function test_fem()
    % TEST_FEM Finite-element wrappers (run by run_tests).
    %
    % Expected values: the Rust functions through their C exports, checked for agreement
    % between the wrapper and closed forms of a square mesh.
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_fem');
end

%!function [nodes, triangles] = square(n)
%!  [x, y] = meshgrid((0:n) / n);
%!  nodes = [x(:) y(:)];
%!  id = reshape(1:(n + 1)^2, n + 1, n + 1);
%!  a = id(1:n, 1:n)(:);
%!  b = id(1:n, 2:end)(:);
%!  c = id(2:end, 2:end)(:);
%!  d = id(2:end, 1:n)(:);
%!  triangles = [a b c; a c d];
%!endfunction

%!test
%! [nodes, triangles] = square(16);
%! j = ricemath.sections.fem_torsion_constant(nodes, triangles);
%! assert(j, 0.1406, -0.01);
%! assert(ricemath.sections.fem_warping_constant(nodes, triangles) > 0);
%! assert(ricemath.sections.fem_shear_centre(nodes, triangles), [0.5 0.5], 1e-8);
%! s = ricemath.sections.fem_shear_areas_cowper(nodes, triangles, 0.3);
%! assert(s.ky, 10 * 1.3 / (12 + 11 * 0.3), -0.01);
%! p = ricemath.sections.fem_shear_areas_pilkey(nodes, triangles, 0);
%! assert(p.kz, 5 / 6, -0.01);
%! assert(class(ricemath.sections.fem_torsion_constant(single(nodes), triangles)), 'single');

%!error <triangles> ricemath.sections.fem_torsion_constant([0 0; 1 0; 0 1], [0 1 2])
%!test
%! [out, err] = ricemath.sections.fem_torsion_constant([0 0; 1 0; 0 1], [1 2 9]);
%! assert(isempty(out));
%! assert(err.kind_name, 'invalid_input');
