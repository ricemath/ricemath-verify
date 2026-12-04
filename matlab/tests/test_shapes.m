function test_shapes()
    % TEST_SHAPES Slice lengths, native bits, buffers and callback results.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given real vectors, when reduced, then results match one native Rust run.
%! % Rust probe: l2_norm([3,4])=4014000000000000; l1_norm=401c000000000000.
%! % rel_l{1,2}_error and rel_max_error([3,4],[6,8])=3ff0000000000000.
%! for narrow = [false, true]
%!     x = [3, 4];
%!     if narrow, x = single(x); end
%!     assert(ricemath.verify.l2_norm(x), cast(5, class(x)));
%!     assert(ricemath.verify.l1_norm(x.'), cast(7, class(x)));
%!     for name = {'rel_l2_error', 'rel_l1_error', 'rel_max_error'}
%!         value = feval(['ricemath.verify.' name{1}], x, 2 * x.');
%!         assert(typecast(double(value), 'uint64'), uint64(hex2dec('3ff0000000000000')));
%!     end
%!     result = ricemath.verify.max_abs_error(x, 2 * x.');
%!     assert(result.value, cast(4, class(x))); assert(result.index, uint64(1));
%!     result = ricemath.verify.max_ulp_distance(x, x);
%!     assert(result.value, uint64(0)); assert(result.index, uint64(0));
%!     result = ricemath.verify.max_ulp_error(double(x), x);
%!     assert(result.value, 0); assert(result.index, uint64(0));
%!     result = ricemath.verify.growth_fit(cast([1, 2, 4], class(x)), ...
%!                                          cast([1; 2; 4], class(x)));
%!     assert(result.exponent, cast(1, class(x))); assert(result.intercept, cast(0, class(x)));
%!     tier = struct('kind', 1, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
%!     result = ricemath.verify.first_passing([tier, tier], x(1), x(1));
%!     assert(result.value, uint64(0)); assert(result.present, int32(1));
%! end
%!test
%! % Given mismatched lengths, when called, then the binding preserves the error identifier.
%! for name = {'max_ulp_error', 'growth_fit', 'rel_l2_error', 'rel_max_error', ...
%!              'max_abs_error', 'rel_l1_error', 'max_ulp_distance'}
%!     try
%!         feval(['ricemath.verify.' name{1}], [1, 2], 1);
%!         error('test:missing', 'Expected a length error');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:verify:invalid_input');
%!     end
%! end
%!test
%! % Given empty slices and malformed shapes, when called, then core rules apply.
%! assert(ricemath.verify.l1_norm([]), 0); assert(ricemath.verify.l2_norm(single([])), single(0));
%! for args = {{'l2_norm', ones(2)}, {'l1_norm', 1i}, ...
%!              {'first_passing', struct([]), 1, 1}, {'growth_fit', [], []}}
%!     try
%!         feval(['ricemath.verify.' args{1}{1}], args{1}{2:end});
%!         error('test:missing', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:verify:invalid_input');
%!     end
%! end
