function result = write_summary(varargin)
    % WRITE_SUMMARY Streams summary UTF-8 to w(ctx, bytes, len); out is total bytes on success. Context may be null; callback failures can leave a written prefix.
    % Usage: result = ricemath.verify.write_summary(score)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: score follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('write_summary', varargin{:});
end
