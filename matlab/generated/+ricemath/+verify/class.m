function result = class(varargin)
    % CLASS Classifies x; output is a dimensionless tag 0..8 in core Class order.
    % Usage: result = ricemath.verify.class(x)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: x follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('class', varargin{:});
end
