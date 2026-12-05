function result = l2_norm(varargin)
    % L2_NORM l2_norm: lengths count elements; result uses input units.
    % Usage: result = ricemath.verify.l2_norm(x)
    % Inputs: real vectors, text rows, or C structs; lengths are inferred.
    % Input units: x follow the C header description above.
    % Output: typed numeric scalar or C result struct; text is a uint8 column.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('l2_norm', varargin{:});
end
