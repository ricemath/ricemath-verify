function [result, err] = max_ulp_distance(varargin)
    % MAX_ULP_DISTANCE max_ulp_distance: lengths count elements; relative results are dimensionless, maxima keep the first index.
    % Usage: result = ricemath.verify.max_ulp_distance(expected, got)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: expected, got follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('max_ulp_distance', varargin{:});
    else
        result = ricemath_verify_call('max_ulp_distance', varargin{:});
    end
end
