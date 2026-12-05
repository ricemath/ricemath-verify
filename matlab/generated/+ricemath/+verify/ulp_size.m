function result = ulp_size(varargin)
    % ULP_SIZE ULP spacing in the input units.
    % Usage: result = ricemath.verify.ulp_size(x)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: x follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('ulp_size', varargin{:});
end
