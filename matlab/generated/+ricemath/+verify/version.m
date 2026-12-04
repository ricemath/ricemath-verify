function result = version(varargin)
    % VERSION C library version helper.
    % Usage: result = ricemath.verify.version(code) (version takes no input).
    % Input/output: dimensionless int32 code or library-owned text copied to char.
    % Errors: ricemath:verify:invalid_input for invalid arguments.
    % Copyright (c) 2026 Kevin J. Rice

    result = ricemath_verify_call('version', varargin{:});
end
