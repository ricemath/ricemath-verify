function result = max_ulp_error(varargin)
    % MAX_ULP_ERROR Largest fractional ULP error with its first index; lengths count elements.
    % Usage: result = ricemath.verify.max_ulp_error(oracle, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: oracle, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('max_ulp_error', varargin{:});
end
