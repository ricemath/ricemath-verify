function [result, err] = parse_expect(varargin)
    % PARSE_EXPECT Parses an expectation token from len UTF-8 bytes; names borrow text.
    % Usage: result = ricemath.verify.parse_expect(text)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: text follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('parse_expect', varargin{:});
    else
        result = ricemath_verify_call('parse_expect', varargin{:});
    end
end
