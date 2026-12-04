function result = error_kind_name(varargin)
    % ERROR_KIND_NAME C library error_kind_name helper.
    % Usage: result = ricemath.verify.error_kind_name(code) (version takes no input).
    % Input/output: dimensionless int32 code or library-owned text copied to char.
    % Errors: ricemath:verify:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('error_kind_name', varargin{:});
end
