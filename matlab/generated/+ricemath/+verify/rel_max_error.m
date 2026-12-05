function result = rel_max_error(varargin)
    % REL_MAX_ERROR rel_max_error: lengths count elements; relative results are dimensionless, maxima keep the first index.
    % Usage: result = ricemath.verify.rel_max_error(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('rel_max_error', varargin{:});
end
