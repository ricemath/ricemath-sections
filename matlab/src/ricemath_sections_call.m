function [out, err] = ricemath_sections_call(name, outputs, varargin)
    % RICEMATH_SECTIONS_CALL Call one function of the C library through the MEX gateway.
    %
    %   [out, err] = ricemath_sections_call(name, outputs, arg1, ..., argN)
    %
    % name is the Rust name of the function, for example 'rectangle'. If any argument is
    % single, all arguments become single and the _f32 export runs. Other numeric and logical
    % arguments become double. outputs is the public wrapper output count; one output throws
    % ricemath:sections:<kind name> for a C status; two outputs return err instead.
    % Octave does not find private functions of a namespace folder.
    %
    % Copyright (c) 2026 Kevin J. Rice

    if any(cellfun(@isstruct, varargin))
        [out, err] = uncertain_call(name, outputs, varargin);
        return
    end
    use_single = any(cellfun(@(a) isa(a, 'single'), varargin));
    cls = 'double';
    if use_single
        cls = 'single';
    end
    for k = 1:numel(varargin)
        if isnumeric(varargin{k}) || islogical(varargin{k})
            varargin{k} = cast(varargin{k}, cls);
        end
    end
    [out, err] = ricemath_sections_mex(name, double(use_single), varargin{:});
    if ~isempty(err)
        err = clean_error(err);
        if outputs < 2
            error(['ricemath:sections:' err.kind_name], '%s', err.message);
        end
    end
end

function err = clean_error(err)
    err.message = error_message(err);
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(names)
        if ~bitget(uint32(err.set), k)
            err = rmfield(err, names{k});
        end
    end
    err.argument = floor(err.code / 256) - 1;
    if err.argument < 0
        err = rmfield(err, 'argument');
    end
    for key = {'field', 'reason'}
        if isempty(err.(key{1}))
            err = rmfield(err, key{1});
        end
    end
end

function message = error_message(err)
    switch err.status
        case 1
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 2
            message = sprintf('a polygon needs at least 3 vertices, got %u', err.found);
        case 3
            message = 'the area is 0';
        case 4
            message = sprintf('result %s is out of the range of the float type', err.field);
        otherwise
            message = err.kind_name;
    end
end

function [values, sds] = split_args(args)
    % A scalar struct with the fields value and std_dev stands for a measured number.
    n = numel(args);
    values = zeros(1, n);
    sds = zeros(1, n);
    for k = 1:n
        a = args{k};
        if isstruct(a)
            if ~isscalar(a) || ~isfield(a, 'value') || ~isfield(a, 'std_dev')
                error('ricemath:sections:invalid_input', ...
                      ['argument %d: use a scalar struct with the fields value and std_dev ', ...
                       '(an array of structs is not supported)'], k);
            end
            [v, s] = deal(a.value, a.std_dev);
        else
            [v, s] = deal(a, 0);
        end
        check_scalar(v, s, k);
        values(k) = double(v);
        sds(k) = double(s);
    end
end

function check_scalar(v, s, k)
    if ~isnumeric(v) || ~isscalar(v) || ~isreal(v) || ...
            ~isnumeric(s) || ~isscalar(s) || ~isreal(s)
        error('ricemath:sections:invalid_input', ...
              'argument %d: value and std_dev must be real scalars', k);
    end
    if isa(v, 'single') || isa(s, 'single')
        error('ricemath:sections:invalid_input', ...
              'single precision is not supported with uncertain inputs');
    end
end

function [out, err] = uncertain_call(name, outputs, args)
    % The inputs count as independent. An array of structs is not supported.
    [values, sds] = split_args(args);
    [raw, err] = ricemath_sections_mex(['u:' name], 0, values, sds);
    out = [];
    if ~isempty(err)
        err.message = sprintf('%s: %s', err.kind_name, err.reason);
        if outputs < 2
            error(['ricemath:sections:' err.kind_name], '%s', err.message);
        end
        return
    end
    keys = fieldnames(raw);
    unavailable = struct();
    for k = 1:numel(keys)
        r = raw.(keys{k});
        kind = mod(r.note, 256);
        if kind == 2
            r.value = NaN;
            r.std_dev = NaN;
            unavailable.(keys{k}) = 'no correct std_dev: a formula seam is a jump here';
        elseif kind == 1
            warning('ricemath:sections:near_limit', ...
                    ['near_limit: an input of %s is within 2 standard deviations ', ...
                     'of its limit or of a formula seam'], keys{k});
        end
        raw.(keys{k}) = rmfield(r, 'note');
    end
    if numel(keys) == 1
        out = raw.(keys{1});
    else
        out = raw;
    end
    out.unavailable = unavailable;
end
