function [result, err] = ulp_distance(varargin)
    % ULP_DISTANCE ULP distance; present is 0 for None (out is zero), otherwise 1.
    % Usage: result = ricemath.verify.ulp_distance(a, b)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: a, b follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('ulp_distance', varargin{:});
    else
        result = ricemath_verify_call('ulp_distance', varargin{:});
    end
end
