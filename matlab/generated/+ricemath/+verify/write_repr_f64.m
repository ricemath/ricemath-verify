function [result, err] = write_repr_f64(varargin)
    % WRITE_REPR_F64 Streams Python repr UTF-8 to w; out is bytes written. Failed callbacks may leave a prefix.
    % Usage: result = ricemath.verify.write_repr_f64(x)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: x follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('write_repr_f64', varargin{:});
    else
        result = ricemath_verify_call('write_repr_f64', varargin{:});
    end
end
