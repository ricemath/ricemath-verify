function result = signed_ulp_error(varargin)
    % SIGNED_ULP_ERROR Signed fractional ULP error; oracle and output are double precision.
    % Usage: result = ricemath.verify.signed_ulp_error(oracle, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: oracle, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('signed_ulp_error', varargin{:});
end
