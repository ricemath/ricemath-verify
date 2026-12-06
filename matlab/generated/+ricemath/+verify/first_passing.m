function [result, err] = first_passing(varargin)
    % FIRST_PASSING Finds the first passing tolerance in a nonempty list of len tiers.
    % Usage: result = ricemath.verify.first_passing(tiers, expected, got)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: tiers, expected, got follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('first_passing', varargin{:});
    else
        result = ricemath_verify_call('first_passing', varargin{:});
    end
end
