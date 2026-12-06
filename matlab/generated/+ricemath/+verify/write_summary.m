function [result, err] = write_summary(varargin)
    % WRITE_SUMMARY Streams summary UTF-8 to w(ctx, bytes, len); out is total bytes on success. Context may be null; callback failures can leave a written prefix.
    % Usage: result = ricemath.verify.write_summary(score)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: score follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('write_summary', varargin{:});
    else
        result = ricemath_verify_call('write_summary', varargin{:});
    end
end
