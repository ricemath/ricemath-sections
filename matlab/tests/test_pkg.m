function test_pkg()
    % TEST_PKG Build the Octave package, install it under a temporary prefix and call it.
    %
    % Run from the repository root (run_tests does). Nothing is written into the tree.
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_pkg');
end

%!function cleanup_pkg(work, old_path, old_prefix, old_list)
%!  path(old_path);
%!  if exist(old_list, 'file')
%!    pkg('local_list', old_list);
%!  end
%!  pkg('prefix', old_prefix{1}, old_prefix{2});
%!  if exist(work, 'dir')
%!    confirm_recursive_rmdir(false, 'local');
%!    rmdir(work, 's');
%!  end
%!endfunction

%!test
%! mex_file = file_in_loadpath('ricemath_sections_mex.mex');
%! assert(~isempty(mex_file), 'MEX file is not on the path');
%! work = tempname();
%! mkdir(work);
%! old_path = path();
%! old_prefix = cell(1, 2);
%! [old_prefix{1}, old_prefix{2}] = pkg('prefix');
%! old_list = pkg('local_list');
%! cleanup = onCleanup(@() cleanup_pkg(work, old_path, old_prefix, old_list));
%! entries = strsplit(path(), pathsep());
%! path(strjoin(cellfun(@canonicalize_file_name, entries, 'UniformOutput', false), pathsep()));
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! version = regexp(fileread('Cargo.toml'), '^version = "([^"]+)"', 'tokens', 'once', ...
%!                  'lineanchors');
%! assert(~isempty(strfind(tarball, [version{1} '.tar.gz'])));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'prefix', 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! rmpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
%!        fileparts(mex_file));
%! clear ricemath_sections_mex;
%! pkg('load', 'ricemath-sections');
%! assert(strncmp(which('ricemath.sections.rectangle'), work, numel(work)));
%! assert(strncmp(which('ricemath_sections_mex'), work, numel(work)));
%! r = ricemath.sections.rectangle(3, 2);
%! assert(r.area, 6);
%! pkg('unload', 'ricemath-sections');
%! pkg('uninstall', 'ricemath-sections');
