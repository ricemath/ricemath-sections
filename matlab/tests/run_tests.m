function failures = run_tests()
    % RUN_TESTS Run test() on every matlab/tests/test_*.m and return the failure count.
    %
    %   failures = run_tests()
    %
    % Copyright (c) 2026 Kevin J. Rice

    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + (total - passed);
    end
end
