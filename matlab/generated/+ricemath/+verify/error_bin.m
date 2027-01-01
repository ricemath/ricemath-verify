function [result, err] = error_bin(varargin)
    % ERROR_BIN Finds the error bin; present zero means None, any other value means Some(ulps). Both aliases use u64 distances.
    % Usage: result = ricemath.verify.error_bin(bins, ulps, present)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: bins, ulps, present follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('error_bin', varargin{:});
    else
        result = ricemath_verify_call('error_bin', varargin{:});
    end
end
