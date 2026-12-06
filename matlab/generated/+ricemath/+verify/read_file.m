function [result, err] = read_file(varargin)
    % READ_FILE Reads a UTF-8 path of len bytes into buffer with capacity bytes; out is bytes written, without a terminator. Insufficient capacity leaves buffer and out unchanged.
    % Usage: result = ricemath.verify.read_file(path)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: path follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('read_file', varargin{:});
    else
        result = ricemath_verify_call('read_file', varargin{:});
    end
end
