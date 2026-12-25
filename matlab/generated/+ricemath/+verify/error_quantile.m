function [result, err] = error_quantile(varargin)
    % ERROR_QUANTILE Builds a 4 by 8 histogram from a case list and finds the first error bin at rank max(1, ceil(num * n / den)); present zero in out means None.
    % Usage: result = ricemath.verify.error_quantile(axis, cases, num, den)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: axis, cases, num, den follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('error_quantile', varargin{:});
    else
        result = ricemath_verify_call('error_quantile', varargin{:});
    end
end
