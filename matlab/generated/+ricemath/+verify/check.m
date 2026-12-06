function [result, err] = check(varargin)
    % CHECK Checks a C tolerance; output is 0 or 1.
    % Usage: result = ricemath.verify.check(tolerance, expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: tolerance, expected, got follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('check', varargin{:});
    else
        result = ricemath_verify_call('check', varargin{:});
    end
end
