% EXAMPLE Typical calls of the ricemath-verify functions.
% Copyright (c) 2026 Kevin J. Rice

fprintf('ulp_size(1) = %.12g\n', ricemath.verify.ulp_size(1));
fprintf('abs_error(1, 3.5) = %.12g\n', ricemath.verify.abs_error(1, 3.5));
fprintf('l2_norm([3 4]) = %.12g\n', ricemath.verify.l2_norm([3, 4]));
worst = ricemath.verify.max_abs_error([1, 2, 3], [1, 2.5, 3]);
fprintf('max_abs_error: value = %.12g, index = %d\n', worst.value, worst.index);
fprintf('ulp_size(single(1)) = %.12g\n', ricemath.verify.ulp_size(single(1)));
[value, err] = ricemath.verify.ulp_size(Inf);
fprintf('error: empty = %d, kind = %s, field = %s\n', isempty(value), err.kind_name, err.field);
