function test_uncertain()
    % TEST_UNCERTAIN Uncertain calls: records in, same value bits, reference gradients,
    % std_dev 0 exact, bad std_dev error, struct arrays refused (run by run_tests).
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_uncertain');
end

%!function rows = reference_rows()
%!  root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
%!  text = fileread(fullfile(root, 'tests', 'data', 'uncertain_reference.tsv'));
%!  lines = strsplit(text, "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#'
%!      continue
%!    end
%!    f = strsplit(lines{k}, "\t");
%!    rows(end + 1, :) = {f{1}, f{2}, str2double(strsplit(f{3}, ',')), str2double(strsplit(f{4}, ','))};
%!  end
%!endfunction

%!test
%! rows = reference_rows();
%! assert(size(rows, 1) > 20);
%! for k = 1:size(rows, 1)
%!   [fn, output, x, g] = rows{k, :};
%!   args = num2cell(x);
%!   if numel(x) == 1, plain = ricemath.sections.(fn)(x(1)); else, plain = ricemath.sections.(fn)(args{:}); end
%!   exact = cellfun(@(v) struct('value', v, 'std_dev', 0), args, 'UniformOutput', false);
%!   r = ricemath.sections.(fn)(exact{:});
%!   if isstruct(plain), want = plain.(output); got = r.(output); else, want = plain; got = r; end
%!   assert(strcmp(num2hex(got.value), num2hex(want)));
%!   assert(got.std_dev, 0);
%!   assert(got.gradient, g, 1e-9 * max(1, max(abs(g))));
%! end

%!test
%! r = ricemath.sections.torsion_circle(struct('value', 10, 'std_dev', 0.1));
%! assert(r.std_dev, 392.6990816987241548 * 0.1, 1e-9 * 40);
%! assert(isempty(fieldnames(r.unavailable)));
%! assert(class(ricemath.sections.torsion_circle(10)), 'double');

%!error <std_dev> ricemath.sections.torsion_circle(struct('value', 10, 'std_dev', -1));
%!error <std_dev> ricemath.sections.torsion_circle(struct('value', 10, 'std_dev', NaN));
%!error <array of structs> ricemath.sections.torsion_circle(struct('value', {1, 2}, 'std_dev', {0, 0}));
%!error <single precision> ricemath.sections.torsion_circle(struct('value', single(10), 'std_dev', 0.1));
