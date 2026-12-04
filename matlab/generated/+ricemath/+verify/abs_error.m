function result = abs_error(varargin)
    % ABS_ERROR Absolute error in the input units.
    % Usage: result = ricemath.verify.abs_error(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('abs_error', varargin{:});
end
