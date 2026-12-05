function result = first_passing(varargin)
    % FIRST_PASSING Finds the first passing tolerance in a nonempty list of len tiers.
    % Usage: result = ricemath.verify.first_passing(tiers, expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: tiers, expected, got follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('first_passing', varargin{:});
end
