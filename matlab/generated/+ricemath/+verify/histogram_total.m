function [result, err] = histogram_total(varargin)
    % HISTOGRAM_TOTAL Builds a 4 by 8 histogram from a case list and writes the saturating total of all counts.
    % Usage: result = ricemath.verify.histogram_total(axis, cases)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: axis, cases follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('histogram_total', varargin{:});
    else
        result = ricemath_verify_call('histogram_total', varargin{:});
    end
end
