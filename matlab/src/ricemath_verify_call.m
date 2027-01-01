function [result, err] = ricemath_verify_call(name, varargin)
    % RICEMATH_VERIFY_CALL Broadcast real inputs and call the shared MEX gateway.
    % With two outputs a C status is returned in err (a struct) and result is [].
    % Copyright (c) 2026 Kevin J. Rice

    err = [];

    slices = {'max_ulp_error', 'first_passing', 'growth_fit', 'l2_norm', 'l1_norm', ...
              'rel_l2_error', 'rel_max_error', 'max_abs_error', 'rel_l1_error', ...
              'max_ulp_distance', 'parse_f64', 'parse_f32', 'parse_table', 'read_file', ...
              'write_summary', 'write_markdown', 'parse_expect', 'write_repr_f64', ...
              'error_bin', 'x_bin'};
    if any(strcmp(name, slices))
        [result, err] = gateway(nargout, name, varargin{:});
        return
    end
    arrays = cellfun(@isnumeric, varargin);
    shape = 0;
    for index = find(arrays)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:verify:invalid_input', 'Expected full real double or single arrays');
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:verify:invalid_input', 'Input shapes must broadcast');
        end
    end
    for index = find(arrays)
        value = varargin{index};
        dims = [size(value), ones(1, ndims(shape) - ndims(value))];
        varargin{index} = repmat(value, size(shape) ./ max(dims, 1));
    end
    [result, err] = gateway(nargout, name, varargin{:});
end

function [result, err] = gateway(outputs, name, varargin)
    % GATEWAY Call the MEX file with one or two outputs.
    err = [];
    if outputs > 1
        [result, err] = ricemath_verify_mex(name, varargin{:});
    else
        result = ricemath_verify_mex(name, varargin{:});
    end
end
