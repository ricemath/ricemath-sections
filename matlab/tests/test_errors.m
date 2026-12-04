function test_errors()
    % TEST_ERRORS Check both public error forms and caller-owned diagnostics.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid dimensions, both forms retain the core field and reason.
%! f = @ricemath.sections.rectangle;
%! try
%!     f(0, 2);
%!     error('test:missing_error', 'expected invalid_input');
%! catch err
%!     assert(err.identifier, 'ricemath:sections:invalid_input');
%!     assert(err.message, 'invalid input width: must be finite and greater than 0');
%! end
%! [r, err] = f(0, 2);
%! assert(isempty(r));
%! assert(err.status, 1);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.code, 257);
%! assert(err.field, 'width');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input width: must be finite and greater than 0');

%!test
%! % Given too few vertices, both forms retain the observed zero count.
%! f = @ricemath.sections.polygon;
%! try
%!     f([]);
%!     error('test:missing_error', 'expected too_few_vertices');
%! catch err
%!     assert(err.identifier, 'ricemath:sections:too_few_vertices');
%!     assert(err.message, 'a polygon needs at least 3 vertices, got 0');
%! end
%! [r, err] = f([]);
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'too_few_vertices');
%! assert(err.code, 2);
%! assert(err.found, uint64(0));
%! assert(err.message, 'a polygon needs at least 3 vertices, got 0');

%!test
%! % Given collinear vertices, both forms report the core zero-area error.
%! f = @ricemath.sections.polygon;
%! xy = [0, 0, 1, 0, 2, 0];
%! try
%!     f(xy);
%!     error('test:missing_error', 'expected zero_area');
%! catch err
%!     assert(err.identifier, 'ricemath:sections:zero_area');
%!     assert(err.message, 'the area is 0');
%! end
%! [r, err] = f(xy);
%! assert(isempty(r));
%! assert(err.status, 3);
%! assert(err.kind_name, 'zero_area');
%! assert(err.code, 3);
%! assert(err.message, 'the area is 0');

%!test
%! % Given overflowing dimensions, both forms retain the result field.
%! f = @ricemath.sections.rectangle;
%! try
%!     f(realmax, realmax);
%!     error('test:missing_error', 'expected out_of_range');
%! catch err
%!     assert(err.identifier, 'ricemath:sections:out_of_range');
%!     assert(err.message, 'result area is out of the range of the float type');
%! end
%! [r, err] = f(realmax, realmax);
%! assert(isempty(r));
%! assert(err.status, 4);
%! assert(err.kind_name, 'out_of_range');
%! assert(err.code, 4);
%! assert(err.field, 'area');
%! assert(err.message, 'result area is out of the range of the float type');

%!test
%! % Given valid dimensions, the second output is empty in either precision.
%! for cls = {'double', 'single'}
%!     [r, err] = ricemath.sections.rectangle(cast(2, cls{1}), 3);
%!     assert(isempty(err));
%!     assert(r.area, cast(6, cls{1}));
%! end

%!test
%! % Given single precision errors, both forms preserve each fixture error kind.
%! funcs = {@() ricemath.sections.rectangle(single(0), 2), ...
%!          @() ricemath.sections.polygon(single([])), ...
%!          @() ricemath.sections.polygon(single([0 0 1 0 2 0])), ...
%!          @() ricemath.sections.rectangle(realmax('single'), realmax('single'))};
%! for k = 1:numel(funcs)
%!     [r, err] = funcs{k}();
%!     assert(isempty(r));
%!     assert(err.status, k);
%!     try
%!         funcs{k}();
%!         error('test:missing_error', 'expected a core error');
%!     catch thrown
%!         assert(thrown.identifier, ['ricemath:sections:' err.kind_name]);
%!         assert(thrown.message, err.message);
%!     end
%! end

%!test
%! % Given a vector that fails after one result, no partial result escapes.
%! [r, err] = ricemath.sections.rectangle([2 0], 3);
%! assert(isempty(r));
%! assert(err.argument, 0);
%! assert(~isfield(err, 'found'));
%! [r, err] = ricemath.sections.rectangle(2, 3);
%! assert(isempty(err) && r.area == 6);
