function result = read_file(varargin)
    % READ_FILE Reads a UTF-8 path of len bytes into buffer with capacity bytes; out is bytes written, without a terminator. Insufficient capacity leaves buffer and out unchanged.
    % Usage: result = ricemath.verify.read_file(path)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: path follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('read_file', varargin{:});
end
