function result = l1_norm(varargin)
    % L1_NORM l1_norm: lengths count elements; result uses input units.
    % Usage: result = ricemath.verify.l1_norm(x)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: x follow the C header description above.
    % Output: typed numeric scalar or C result struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('l1_norm', varargin{:});
end
