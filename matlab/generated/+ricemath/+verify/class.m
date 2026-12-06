function [result, err] = class(varargin)
    % CLASS Classifies x; output is a dimensionless tag 0..8 in core Class order.
    % Usage: result = ricemath.verify.class(x)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: x follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('class', varargin{:});
    else
        result = ricemath_verify_call('class', varargin{:});
    end
end
