function out = ricemath_sections_call(name, varargin)
    % RICEMATH_SECTIONS_CALL Call one function of the C library through the MEX gateway.
    %
    %   out = ricemath_sections_call(name, arg1, ..., argN)
    %
    % name is the Rust name of the function, for example 'rectangle'. If any argument is
    % single, all arguments become single and the _f32 export runs. Other numeric and logical
    % arguments become double. The gateway checks the rest and throws
    % ricemath:sections:<kind name> for a C status. This is a plain function on the path:
    % Octave does not find private functions of a namespace folder.
    %
    % Copyright (c) 2026 Kevin J. Rice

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
    out = ricemath_sections_mex(name, double(use_single), varargin{:});
end
