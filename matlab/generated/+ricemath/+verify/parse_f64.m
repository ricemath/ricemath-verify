function result = parse_f64(varargin)
    % PARSE_F64 Parses len UTF-8 bytes at text with core float grammar.
    % Usage: result = ricemath.verify.parse_f64(text)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Input units: text follow the C header description above.
    % Output: out; optional results have C fields out (uint64), present (int32).
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('parse_f64', varargin{:});
end
