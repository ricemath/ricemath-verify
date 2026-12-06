function [result, err] = ulp_size(varargin)
    % ULP_SIZE ULP spacing in the input units.
    % Usage: result = ricemath.verify.ulp_size(x)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: x follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('ulp_size', varargin{:});
    else
        result = ricemath_verify_call('ulp_size', varargin{:});
    end
end
