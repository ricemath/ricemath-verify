function result = class_match(varargin)
    % CLASS_MATCH Compares expected and got classes; output is `int32_t` 0 or 1.
    % Usage: result = ricemath.verify.class_match(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('class_match', varargin{:});
end
