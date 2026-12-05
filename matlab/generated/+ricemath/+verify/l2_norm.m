function result = l2_norm(varargin)
    % L2_NORM l2_norm: lengths count elements; result uses input units.
    % Usage: result = ricemath.verify.l2_norm(x)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: x follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('l2_norm', varargin{:});
end
