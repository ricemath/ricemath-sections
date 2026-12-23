function seen = test_formed()
    % Copyright (c) 2026 Kevin J. Rice
    %
    % TEST_FORMED Given independent references, both precisions meet the Rust bound.
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    count = 0;
    seen = {};
    for file = {'fillets', 'tapered'}
        stream = fopen(fullfile(root, 'tests', 'data', [file{1} '.tsv']), 'r');
        cleanup = onCleanup(@() fclose(stream));
        line = fgetl(stream);
        while ischar(line)
            if ~isempty(line) && line(1) ~= '#'
                fields = strsplit(strtrim(line));
                p = cellfun(@str2double, fields(4:8));
                if strcmp(file{1}, 'fillets')
                    name = [fields{2} '_filleted'];
                    if strcmp(fields{2}, 'angle')
                        p = p([2, 1, 3, 5]);
                    end
                elseif strcmp(fields{2}, 'i')
                    name = 'i_shape_symmetric_tapered';
                else
                    name = 'channel_tapered';
                end
                if strcmp(fields{1}, 'f32')
                    p = single(p);
                end
                args = num2cell(p);
                fn = str2func(['ricemath.sections.' name]);
                result = fn(args{:});
                names = {'area', 'cx', 'cy', 'ixx', 'iyy', 'ixy'};
                for k = 1:6
                    expected = str2double(fields{8 + k});
                    scale = abs(expected);
                    if k == 6
                        scale = double(result.ixx) + double(result.iyy);
                    end
                    assert(abs(double(result.(names{k})) - expected) <= ...
                           128 * double(eps(class(p))) * scale);
                end
                args{end} = cast(-1, class(p));
                [out, err] = fn(args{:});
                assert(isempty(out) && ~isempty(err));
                seen{end + 1} = [fields{1} ':' name];
                count = count + 1;
            end
            line = fgetl(stream);
        end
        clear cleanup;
    end
    assert(count == 70);
end

%!test
%! test_formed();
