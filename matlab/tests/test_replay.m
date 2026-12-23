function test_replay()
    % TEST_REPLAY Compare every native fixture row through the public wrappers.
    %
    % Copyright (c) 2026 Kevin J. Rice

    path = getenv('RICEMATH_SECTIONS_RESULTS');
    assert(~isempty(path), 'RICEMATH_SECTIONS_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), sprintf('\n'));
    counts = [0 0];
    seen = {};
    differences = {};
    ending = [];
    for k = 1:numel(lines)
        line = lines{k};
        if strncmp(line, 'END ', 4)
            assert(isempty(ending) && k == numel(lines), 'END must occur once, last');
            ending = str2double(line(5:end));
            continue
        end
        fields = strsplit(line, sprintf('\t'));
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'invalid R row');
        precision = find(strcmp(fields{2}, {'f64', 'f32'}));
        assert(~isempty(precision), 'unknown precision');
        counts(precision) = counts(precision) + 1;
        seen{end + 1} = [fields{2} ':' fields{3}];
        try
            replay_row(fields, precision);
        catch err
            differences{end + 1} = sprintf('line %d, %s: %s', k, fields{3}, err.message);
        end
    end
    fprintf('MATLAB replay: %d rows (f64 %d, f32 %d), %d differences\n', ...
            sum(counts), counts(1), counts(2), numel(differences));
    fprintf('%s\n', differences{1:min(10, numel(differences))});
    assert(isequal(sum(counts), ending), 'END count differs');
    assert(counts, [669 669]);
    [names, err] = ricemath_sections_mex('functions', 0);
    assert(isempty(err));
    % Transform functions have no R rows in the native fixture emitter.
    seen = [seen, test_formed()];
    fixture_names = setdiff(names, {'shift', 'rotate', 'principal', ...
                                    'hollow_rectangle_rounded', 'i_shape_symmetric_filleted'});
    for precision = {'f64', 'f32'}
        for k = 1:numel(fixture_names)
            assert(any(strcmp(seen, [precision{1} ':' fixture_names{k}])), ...
                   ['missing fixture function ' fixture_names{k}]);
        end
    end
    assert(isempty(differences), 'fixture replay differs');
    check_transforms(lines);
end

function check_transforms(lines)
    % Derive transform R rows from native section fields, without new fixture values.
    for precision = {'f64', 'f32'}
        prefix = sprintf('R\t%s\trectangle\t', precision{1});
        k = find(strncmp(lines, prefix, numel(prefix)), 1);
        row = strsplit(lines{k}, sprintf('\t'));
        values = strsplit(row{7}, ',');
        zero = {num2hex(0)};
        inputs = {[values(4:6), values(1), zero, zero], ...
                  [values(4:6), zero], values(4:6)};
        outputs = {values(4:6), values(4:6), values(8:10)};
        names = {'shift', 'rotate', 'principal'};
        for k = 1:numel(names)
            row{3} = names{k};
            row{5} = strjoin(inputs{k}, ',');
            row{7} = strjoin(outputs{k}, ',');
            replay_row(row, 1 + strcmp(precision{1}, 'f32'));
        end
    end
    fprintf('MATLAB replay: 32 fixture and transform functions covered\n');
end

function replay_row(fields, precision)
    args = decode(fields{5});
    if precision == 2
        args = single(args);
    end
    switch fields{3}
        case {'polygon', 'polygon_plastic', 'composite', 'torsion_thin_wall_open_approx'}
            inputs = {args};
        case 'torsion_thin_wall_closed'
            inputs = {args(1), args(2:end)};
        otherwise
            inputs = num2cell(args);
    end
    wrapper = str2func(['ricemath.sections.' fields{3}]);
    [result, err] = wrapper(inputs{:});
    status = str2double(fields{6});
    if status == 0
        assert(isempty(err));
        if isstruct(result)
            values = struct2cell(result);
            result = vertcat(values{:});
        end
        actual = strjoin(cellstr(lower(num2hex(double(result(:))))), ',');
        assert(actual, fields{7}, 'result bits (including NaN)');
    else
        assert(isempty(result) && isstruct(err));
        assert(err.status, status);
        kinds = {'invalid_input', 'too_few_vertices', 'zero_area', 'out_of_range'};
        assert(err.kind_name, kinds{status});
        assert(mod(err.code, 256), status);
        assert(fields{7}, '-');
        check_detail(err, fields, args);
    end
end

function check_detail(err, fields, args)
    status = err.status;
    if strcmp(fields{8}, '-')
        assert(~isfield(err, 'field'));
    else
        assert(err.field, fields{8});
    end
    if status == 1
        file = which(['ricemath.sections.' fields{3}]);
        params = regexp(fileread(file), '^function[^\n]*\(([^)]*)\)', 'tokens', 'once');
        names = strsplit(params{1}, ', ');
        position = find(strcmp(names, err.field)) - 1;
        if isempty(position)
            position = 0; % Core slice and part fields alias the first C argument.
        end
        assert(err.argument, position);
        assert(err.code, status + 256 * (position + 1));
        assert(isfield(err, 'reason') && ~isempty(err.reason));
    else
        assert(err.code, status);
        assert(~isfield(err, 'argument') && ~isfield(err, 'reason'));
    end
    assert(err.set, 2 * (status == 2));
    assert(isfield(err, 'found'), status == 2);
    if status == 2
        assert(err.found, uint64(numel(args) / 2));
    end
    for name = {'expected', 'index', 'expected_value', 'found_value'}
        assert(~isfield(err, name{1}));
    end
end

function values = decode(text)
    values = [];
    if ~strcmp(text, '-')
        parts = strsplit(text, ',');
        assert(all(cellfun(@(p) ~isempty(regexp(p, '^[0-9a-f]{16}$', 'once')), parts)));
        values = hex2num(char(parts)).';
    end
end

%!test
%! % Given native results, every fixture has matching status, bits and core field.
%! test_replay();

%!test
%! % Given an unset results variable, replay names the missing configuration.
%! saved = getenv('RICEMATH_SECTIONS_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_SECTIONS_RESULTS', saved));
%! setenv('RICEMATH_SECTIONS_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_SECTIONS_RESULTS');
