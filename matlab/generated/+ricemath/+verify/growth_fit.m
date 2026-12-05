function result = growth_fit(varargin)
    % GROWTH_FIT Fits log2 errors to log2 sizes, returning exponent and intercept.
    % Usage: result = ricemath.verify.growth_fit(sizes, errors)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: sizes, errors follow the C header description above.
    % Output: typed numeric scalar or C result struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('growth_fit', varargin{:});
end
