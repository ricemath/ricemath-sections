function test_shapes()
    % TEST_SHAPES Slice wrapper tests (run by run_tests).
    %
    % Expected IEEE bits come from one run of the Rust functions through their C
    % exports using ctypes, in both precisions: thin-wall closed(6, [(3,.2),(2,.3)]),
    % thin-wall open([(3,.2),(2,.3)]), polygon and polygon_plastic on the vertices
    % [(0,0),(3,0),(3,2),(0,2)]. These are direct Rust results, not oracle fixtures.
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_shapes');
end

%!function h = bits_of(x)
%!  h = lower(num2hex(x));
%!endfunction

%!test
%! for use_single = [false true]
%!   w = 100; h = 60; t = 5; r = 10;
%!   d = 200; fw = 100; ft = 10; wt = 6; rr = 12;
%!   if use_single
%!     w = single(w); h = single(h); t = single(t); r = single(r);
%!     d = single(d); fw = single(fw); ft = single(ft); wt = single(wt); rr = single(rr);
%!   end
%!   rounded = ricemath.sections.hollow_rectangle_rounded(w, h, t, r);
%!   assert(abs(double(rounded.area) - (100*60 - 90*50 - (4-pi)*(10^2-5^2))) < 2e-3);
%!   assert(rounded.cx, cast(50, class(w)));
%!   assert(rounded.cy, cast(30, class(w)));
%!   filleted = ricemath.sections.i_shape_symmetric_filleted(d, fw, ft, wt, rr);
%!   assert(abs(double(filleted.area) - (3080 + (4-pi)*12^2)) < 2e-3);
%!   assert(filleted.cx, cast(50, class(d)));
%!   assert(filleted.cy, cast(100, class(d)));
%! end
%!
%!test
%! f = @ricemath.sections.torsion_thin_wall_closed;
%! assert(bits_of(f(6, [3 .2 2 .3])), '401a95a95a95a95a');
%! assert(bits_of(f(6, single([3; .2; 2; .3]))), '40d4ad4b');

%!test
%! f = @ricemath.sections.torsion_thin_wall_open_approx;
%! assert(bits_of(f([3 .2 2 .3])), '3f9a9fbe76c8b43b');
%! assert(bits_of(f(single([3; .2; 2; .3]))), '3cd4fdf5');

%!test
%! for use_single = [false true]
%!   xy = [0 0 3 0 3 2 0 2];
%!   expected = ['4008000000000000'; '4012000000000000'; ...
%!               '3ff8000000000000'; '3ff0000000000000'];
%!   if use_single
%!     xy = single(xy.');
%!     expected = ['40400000'; '40900000'; '3fc00000'; '3f800000'];
%!   end
%!   p = ricemath.sections.polygon_plastic(xy);
%!   assert(bits_of([p.zpx; p.zpy; p.x_pna; p.y_pna]), expected);
%! end

%!test
%! expected64 = ['4018000000000000'; '3ff8000000000000'; '3ff0000000000000'; ...
%!   '4000000000000000'; '4012000000000000'; '0000000000000000'; ...
%!   '401a000000000000'; '4012000000000000'; '4000000000000000'; ...
%!   '3ff921fb54442d18'; '3fe279a74590331c'; '3febb67ae8584caa'; ...
%!   '3febb67ae8584caa'; '3fe279a74590331c'; '3ff8000000000000'; ...
%!   '3ff8000000000000'; '3ff0000000000000'; '3ff0000000000000'; ...
%!   '4000000000000000'; '4000000000000000'; '4008000000000000'; ...
%!   '4008000000000000'];
%! expected32 = ['40c00000'; '3fc00000'; '3f800000'; '40000000'; '40900000'; ...
%!   '00000000'; '40d00000'; '40900000'; '40000000'; '3fc90fdb'; ...
%!   '3f13cd3a'; '3f5db3d7'; '3f5db3d7'; '3f13cd3a'; '3fc00000'; ...
%!   '3fc00000'; '3f800000'; '3f800000'; '40000000'; '40000000'; ...
%!   '40400000'; '40400000'];
%! for use_single = [false true]
%!   xy = [0 0 3 0 3 2 0 2];
%!   expected = expected64;
%!   if use_single
%!     xy = single(xy.');
%!     expected = expected32;
%!   end
%!   p = ricemath.sections.polygon(xy);
%!   values = struct2cell(p);
%!   assert(bits_of(vertcat(values{1:22})), expected);
%!   assert(isnan(p.zpx) && isnan(p.zpy));
%! end

%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! % The MEX generator does not wrap the FEM C functions; MATLAB bindings are later work.
%! expected_skipped = {'fem_torsion_constant'; 'fem_warping_constant'; ...
%!                     'fem_shear_areas_pilkey'; 'fem_shear_areas_cowper'};
%! % The number forms of this language come with their own task.
%! header = fileread(fullfile('capi', 'include', 'ricemath_sections.h'));
%! forms = regexp(header, 'rm_sections_((\w+)_(?:ratio|i64))\(', 'tokens');
%! for k = 1:numel(forms)
%!   plain = fullfile('matlab', 'generated', '+ricemath', '+sections', [forms{k}{2} '.m']);
%!   if exist(plain, 'file') == 2
%!     expected_skipped{end + 1, 1} = forms{k}{1};
%!   end
%! end
%! assert(sort(strsplit(strtrim(skipped), "\n")(:)), sort(expected_skipped));

%!test
%! assert(ricemath.sections.torsion_thin_wall_closed(6, [3 .2 2 .3]), ...
%!        ricemath.sections.torsion_thin_wall_closed(6, [3; .2; 2; .3]));
%! p = ricemath.sections.polygon([0; 0; 3; 0; 3; 2; 0; 2]);
%! assert(size(p.area), [1 1]);
%! assert(class(p.area), 'double');
%! p = ricemath.sections.polygon_plastic(single([0 0 3 0 3 2 0 2]));
%! assert(size(p.zpx), [1 1]);
%! assert(class(p.zpx), 'single');

%!test
%! text = help('ricemath.sections.torsion_thin_wall_closed');
%! assert(~isempty(strfind(text, 'enclosed_area  length^2')));

%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_closed(6, [3 .2 2])
%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_open_approx([3 .2 2])
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon_plastic([0 0 3])
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon([0 0 3])
%!error id=ricemath:sections:too_few_vertices ricemath.sections.polygon([])
%!error id=ricemath:sections:too_few_vertices ricemath.sections.polygon_plastic(single([]))
%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_closed(6, [])
%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_open_approx([])
%!error id=ricemath:sections:invalid_input
%! ricemath.sections.torsion_thin_wall_open_approx(single(zeros(0, 1)))
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon(ones(2, 4))
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon(complex([0 0 3 0 3 2], 1))
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon(sparse([0 0 3 0 3 2]))
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon([0 0 NaN 0 3 2])
%!error id=ricemath:sections:invalid_input ricemath.sections.torsion_thin_wall_closed([6 7], [3 .2])
%!error id=ricemath:sections:invalid_input ricemath.sections.polygon(ones(1, 2, 2))

%!test
%! % A single rectangle part preserves its elastic result bits in both precisions.
%! for use_single = [false true]
%!   parts = [0 3 2 0 0 0 0 0 0 0 1];
%!   width = 3;
%!   if use_single
%!     parts = single(parts.');
%!     width = single(width);
%!   end
%!   got = ricemath.sections.composite(parts);
%!   expected = ricemath.sections.rectangle(width, 2);
%!   names = fieldnames(expected);
%!   for k = 1:22
%!     assert(bits_of(got.(names{k})), bits_of(expected.(names{k})));
%!   end
%!   assert(isnan(got.zpx) && isnan(got.zpy));
%! end

%!test
%! % Parts can be translated and subtracted, with a scalar section result.
%! outer = [0 4 4 0 0 0 0 0 0 0 1];
%! hole = [0 2 2 0 0 0 0 1 1 0 -1];
%! p = ricemath.sections.composite([outer hole]);
%! assert(p.area, 12);
%! assert(p.cx, 2);
%! assert(p.cy, 2);

%!error id=ricemath:sections:invalid_input ricemath.sections.composite(zeros(1, 10))
%!error id=ricemath:sections:zero_area ricemath.sections.composite([])
%!error id=ricemath:sections:invalid_input
%! ricemath.sections.composite([.5 3 2 0 0 0 0 0 0 0 1])
%!error id=ricemath:sections:invalid_input
%! ricemath.sections.composite(single([NaN 3 2 0 0 0 0 0 0 0 1]))
