function result = min_abs(varargin)
    % MIN_ABS Smallest passing absolute bound in input units.
    % Usage: result = ricemath.verify.min_abs(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Units and outputs follow the C header description above.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('min_abs', varargin{:});
end
