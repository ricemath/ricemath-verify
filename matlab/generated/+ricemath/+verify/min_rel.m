function result = min_rel(varargin)
    % MIN_REL Smallest passing dimensionless relative bound.
    % Usage: result = ricemath.verify.min_rel(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Units and outputs follow the C header description above.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('min_rel', varargin{:});
end
