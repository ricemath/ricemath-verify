function result = check(varargin)
    % CHECK Checks a C tolerance; output is 0 or 1.
    % Usage: result = ricemath.verify.check(tolerance, expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: tolerance, expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('check', varargin{:});
end
