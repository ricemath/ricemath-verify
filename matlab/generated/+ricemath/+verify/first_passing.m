function result = first_passing(varargin)
    % FIRST_PASSING Finds the first passing tolerance in a nonempty list of len tiers.
    % Usage: result = ricemath.verify.first_passing(tiers, expected, got)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: tiers, expected, got follow the C header description above.
    % Output: typed numeric scalar or C result struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('first_passing', varargin{:});
end
