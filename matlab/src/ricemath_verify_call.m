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
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = find(arrays)
        value = varargin{index};
        dims = [size(value), ones(1, ndims(shape) - ndims(value))];
        varargin{index} = repmat(value, size(shape) ./ max(dims, 1));
    end
    result = ricemath_verify_mex(name, varargin{:});
end
