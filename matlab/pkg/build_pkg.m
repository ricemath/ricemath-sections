function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Build the Octave package ricemath-sections-<version>.tar.gz under out_dir.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    % The staging folder and the tarball are written under out_dir only. The MEX file is built
    % first (see docs/matlab.md). Run it from the repository root.
    %
    % Copyright (c) 2026 Kevin J. Rice

    root = pwd();
    desc = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    tok = regexp(desc, 'Version:\s*(\S+)', 'tokens', 'once');
    name = ['ricemath-sections-' tok{1}];
    stage = fullfile(out_dir, name);
    if exist(stage, 'dir')
        error('build_pkg:exists', 'staging folder exists: %s', stage);
    end
    inst = fullfile(stage, 'inst');
    mkdir(fullfile(inst, '+ricemath'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath', '+sections'), ...
             fullfile(inst, '+ricemath', '+sections'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(stage, root);
    tarball = fullfile(out_dir, [name '.tar.gz']);
    tar_name = fullfile(out_dir, [name '.tar']);
    tar(tar_name, name, out_dir);
    gzip(tar_name, out_dir);
    delete(tar_name);
end

function write_index(stage, root)
    [status, listing] = system(['python3 -I ' fullfile(root, 'tools', 'matlab', 'gen_mex.py') ...
                                ' --list']);
    if status ~= 0
        error('build_pkg:list', 'gen_mex.py --list failed');
    end
    names = strsplit(strtrim(listing), "\n");
    fid = fopen(fullfile(stage, 'INDEX'), 'w');
    fprintf(fid, 'ricemath-sections >> Cross-section properties\n');
    fprintf(fid, 'Functions\n');
    for k = 1:numel(names)
        fprintf(fid, '  ricemath.sections.%s\n', names{k});
    end
    fclose(fid);
end
