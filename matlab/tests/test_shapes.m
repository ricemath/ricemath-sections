function test_shapes()
    % TEST_SHAPES Slice wrapper tests (run by run_tests).
    %
    % Copyright (c) 2026 Kevin J. Rice

    test(test_shapes);
end

%!test
%! assert(ricemath.sections.torsion_thin_wall_closed(6, [3 .2 2 .3]) > 0);

%!test
%! assert(ricemath.sections.torsion_thin_wall_open_approx([3 .2 2 .3]) > 0);

%!test
%! p = ricemath.sections.polygon_plastic([0 0 3 0 3 2 0 2]);
%! assert(p.zpx > 0);

%!test
%! p = ricemath.sections.polygon([0 0 3 0 3 2 0 2]);
%! assert(p.area, 6);

%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_closed(6, [3 .2 2])
%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_open_approx([3 .2 2])
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon_plastic([0 0 3])
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon([0 0 3])
