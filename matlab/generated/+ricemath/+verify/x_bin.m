function [result, err] = x_bin(varargin)
    % X_BIN Finds the input bin; the f32 alias also uses the core double precision axis and coordinate.
    % Usage: result = ricemath.verify.x_bin(axis, bins, x)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: axis, bins, x follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('x_bin', varargin{:});
    else
        result = ricemath_verify_call('x_bin', varargin{:});
    end
end
