function result = ricemath_verify_call(name, varargin)
    % RICEMATH_VERIFY_CALL Broadcast real inputs and call the shared MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice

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
    result = ricemath_verify_mex(name, varargin{:});
end
