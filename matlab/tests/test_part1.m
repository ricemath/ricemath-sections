function test_part1()
    % TEST_PART1 Tests of the MEX gateway and the generated wrappers (run: test('test_part1')).
    %
    % The expected bits come from one run of the Rust library (the C export called through
    % ctypes): rectangle(3, 2), torsion_circle(2) and principal(4, 2, 1), written as the
    % big-endian hex of each IEEE double.
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_part1');
end

%!function h = bits_of(x)
%!  h = lower(reshape(dec2hex(fliplr(typecast(x, 'uint8')), 2).', 1, []));
%!endfunction

%!test
%! r = ricemath.sections.rectangle(3, 2);
%! assert(bits_of(r.area), '4018000000000000');
%! assert(bits_of(r.ixx), '4000000000000000');

%!test
%! assert(bits_of(ricemath.sections.torsion_circle(2)), '3ff921fb54442d18');

%!test
%! p = ricemath.sections.principal(4, 2, 1);
%! assert(bits_of(p.i1), '4011a827999fcef3');
%! assert(bits_of(p.i2), '3ff95f619980c433');
%! assert(bits_of(p.theta), 'bfd921fb54442d18');

%!test
%! r = ricemath.sections.rectangle([1 2 3; 4 5 6], 2);
%! assert(size(r.area), [2 3]);
%! assert(r.area, 2 * [1 2 3; 4 5 6]);

%!test
%! r = ricemath.sections.rectangle(single(3), 2);
%! assert(class(r.area), 'single');

%!error id=ricemath:sections:invalid_input ricemath.sections.rectangle(-1, 2)

%!test
%! text = fileread('Cargo.toml');
%! tok = regexp(text, '^version = "([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.sections.version(), tok{1});

%!test
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! assert(numel(names) > 0);
%! for k = 1:numel(names)
%!   file = fullfile('matlab', 'generated', '+ricemath', '+sections', [names{k} '.m']);
%!   assert(exist(file, 'file'), 2);
%! end
