function test_docs()
    % TEST_DOCS Keep docs/matlab.md equal to matlab/examples/example.m and its output.
    %
    % Run from the repository root (run_tests does).
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_docs');
end

%!function lines = doc_lines()
%!  lines = strsplit(fileread(fullfile('docs', 'matlab.md')), "\n", 'CollapseDelimiters', false);
%!endfunction

%!function body = fenced_after(lines, start, lang)
%!  % The text of the first fenced block of language lang at or after line start.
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
%! % The text block after the marker equals the output of the example, line by line.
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
%! % The matlab block of the Example section equals the script.
%! lines = doc_lines();
%! marker = find(strcmp(strtrim(lines), '## Example'));
%! assert(numel(marker), 1);
%! block = fenced_after(lines, marker, 'matlab');
%! script = strtrim(fileread(fullfile('matlab', 'examples', 'example.m')));
%! assert(strtrim(block), script);

%!test
%! % The document names every function of the list.
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! text = fileread(fullfile('docs', 'matlab.md'));
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['`' names{k} '`'])), ['not in docs/matlab.md: ' names{k}]);
%! end
