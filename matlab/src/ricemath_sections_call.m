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

    for k = 1:numel(varargin)
        if isstruct(varargin{k})
            [out, err] = uncertain_call(name, outputs, varargin);
            return
        end
    end
    use_single = false;
    for k = 1:numel(varargin)
        use_single = use_single || isa(varargin{k}, 'single');
    end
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
        if outputs < 2
            error(['ricemath:sections:' err.kind_name], '%s', err.message);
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
