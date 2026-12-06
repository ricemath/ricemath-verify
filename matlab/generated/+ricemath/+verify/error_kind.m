function result = error_kind(varargin)
    % ERROR_KIND C library error_kind helper.
    % Usage: result = ricemath.verify.error_kind(code) (version takes no input).
    % Input/output: dimensionless int32 code or library-owned text copied to char.
    % Errors: ricemath:verify:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('error_kind', varargin{:});
end
