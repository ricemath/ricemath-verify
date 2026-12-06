function [result, err] = parse_table(varargin)
    % PARSE_TABLE Validates len UTF-8 bytes; returns column, header and record counts.
    % Usage: result = ricemath.verify.parse_table(text)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: text follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('parse_table', varargin{:});
    else
        result = ricemath_verify_call('parse_table', varargin{:});
    end
end
