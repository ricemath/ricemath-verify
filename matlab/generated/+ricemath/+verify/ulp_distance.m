function result = ulp_distance(varargin)
    % ULP_DISTANCE ULP distance; present is 0 for None (out is zero), otherwise 1.
    % Usage: result = ricemath.verify.ulp_distance(a, b)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: a, b follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('ulp_distance', varargin{:});
end
