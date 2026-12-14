function test_docs()
    % TEST_DOCS Keep docs/matlab.md equal to matlab/examples/example.m and its output.
    % Every matlab block that a text block follows is run, and its output must equal the text block.
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_docs');
end

%!function lines = doc_lines()
%!  lines = strsplit(fileread(fullfile('docs', 'matlab.md')), "\n", 'CollapseDelimiters', false);
%!endfunction

%!function body = fenced_after(lines, start, lang)
%!  first = 0;
%!  for k = start:numel(lines)
%!    if strcmp(strtrim(lines{k}), ['```' lang])
%!      first = k + 1;
%!      break;
%!    end
%!  end
%!  assert(first > 0, ['no ' lang ' block']);
%!  last = first;
%!  while ~strcmp(strtrim(lines{last}), '```')
%!    last = last + 1;
%!  end
%!  body = strjoin(lines(first:last - 1), "\n");
%!endfunction

%!test
%! lines = doc_lines();
%! marker = find(strcmp(strtrim(lines), '<!-- expected output of matlab/examples/example.m -->'));
%! assert(numel(marker), 1);
%! expected = strsplit(fenced_after(lines, marker, 'text'), "\n");
%! % Package path refreshes can warn about sections.angle inside evalc.
%! warning('off', 'Octave:shadowed-function', 'local');
%! old_path = path();
%! cleanup = onCleanup(@() path(old_path));
%! entries = strsplit(old_path, pathsep());
%! path(strjoin(cellfun(@canonicalize_file_name, entries, 'UniformOutput', false), pathsep()));
%! output = evalc('run(fullfile(''matlab'', ''examples'', ''example.m''))');
%! actual = strsplit(strtrim(output), "\n");
%! assert(numel(actual), numel(expected), 'output line count differs');
%! for k = 1:numel(expected)
%!   assert(strcmp(actual{k}, expected{k}), sprintf('docs/matlab.md output line %d differs', k));
%! end

%!test
%! lines = doc_lines();
%! marker = find(strcmp(strtrim(lines), '## Quick start'));
%! assert(numel(marker), 1);
%! block = fenced_after(lines, marker, 'matlab');
%! script = strtrim(fileread(fullfile('matlab', 'examples', 'example.m')));
%! assert(strtrim(block), script);

%!test
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! text = fileread(fullfile('docs', 'matlab.md'));
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['`' names{k} '`'])), ['not in docs/matlab.md: ' names{k}]);
%! end

%!test
%! % Run each matlab block that is followed by a text block, and compare the output.
%! lines = doc_lines();
%! warning('off', 'Octave:shadowed-function', 'local');
%! count = 0;
%! k = 1;
%! while k <= numel(lines)
%!   if strcmp(strtrim(lines{k}), '```matlab')
%!     last = k + 1;
%!     while ~strcmp(strtrim(lines{last}), '```')
%!       last = last + 1;
%!     end
%!     next = last + 1;
%!     while next <= numel(lines) && isempty(strtrim(lines{next}))
%!       next = next + 1;
%!     end
%!     if next <= numel(lines) && strcmp(strtrim(lines{next}), '```text')
%!       code = strjoin(lines(k + 1:last - 1), "\n");
%!       rest = strcmp(strtrim(lines(next + 1:end)), '```');
%!       stop = next + find(rest, 1) - 1;
%!       expected = strjoin(lines(next + 1:stop), "\n");
%!       output = evalc(code);
%!       message = sprintf('docs/matlab.md example at line %d differs', k);
%!       assert(strtrim(output), strtrim(expected), message);
%!       count = count + 1;
%!     end
%!     k = last;
%!   end
%!   k = k + 1;
%! end
%! assert(count >= 32, 'every function and the error example need a checked example');
