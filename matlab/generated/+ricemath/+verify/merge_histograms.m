function [result, err] = merge_histograms(varargin)
    % MERGE_HISTOGRAMS Builds two 4 by 8 histograms from case lists, adds the counts of the second into the first and writes 35 counts to out (32 cells row by row, then under, over, NaN). Unequal axes fail with the name from.
    % Usage: result = ricemath.verify.merge_histograms(axis, cases, from, from_cases)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: axis, cases, from, from_cases follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('merge_histograms', varargin{:});
    else
        result = ricemath_verify_call('merge_histograms', varargin{:});
    end
end
