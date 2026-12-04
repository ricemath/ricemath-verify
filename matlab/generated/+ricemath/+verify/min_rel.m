function result = min_rel(varargin)
    % MIN_REL Smallest passing dimensionless relative bound.
    % Usage: result = ricemath.verify.min_rel(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('min_rel', varargin{:});
end
