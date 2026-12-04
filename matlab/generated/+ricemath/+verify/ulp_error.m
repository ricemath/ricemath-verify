function result = ulp_error(varargin)
    % ULP_ERROR Absolute fractional ULP error; oracle and output are double precision.
    % Usage: result = ricemath.verify.ulp_error(oracle, got)
    % Inputs: real arrays in C argument order; singleton dimensions broadcast.
    % Units and outputs follow the C header description above.
    % Errors: ricemath:verify:<kind> contains the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('ulp_error', varargin{:});
end
