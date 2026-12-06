function [result, err] = write_markdown(varargin)
    % WRITE_MARKDOWN Streams markdown UTF-8 to w; title is title_len UTF-8 bytes; out is total bytes on success. Context may be null; callback failures can leave a written prefix.
    % Usage: result = ricemath.verify.write_markdown(title, score)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: title, score follow the C header description above.
    % Output: typed numeric result or C struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Two outputs: [result, err] returns the C status and detail in err instead of throwing.
    % Copyright (c) 2026 Kevin J. Rice

    err = [];
    if nargout > 1
        [result, err] = ricemath_verify_call('write_markdown', varargin{:});
    else
        result = ricemath_verify_call('write_markdown', varargin{:});
    end
end
