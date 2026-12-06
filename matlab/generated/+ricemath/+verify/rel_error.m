function [result, err] = rel_error(varargin)
    % REL_ERROR Dimensionless relative error.
    % Usage: result = ricemath.verify.rel_error(expected, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: expected, got follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('rel_error', varargin{:});
    else
        result = ricemath_verify_call('rel_error', varargin{:});
    end
end
