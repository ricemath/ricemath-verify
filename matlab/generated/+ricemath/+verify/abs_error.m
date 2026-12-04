function result = abs_error(varargin)
    % ABS_ERROR Absolute error in the input units.
    % Usage: result = ricemath.verify.abs_error(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Units and outputs follow the C header description above.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('abs_error', varargin{:});
end
