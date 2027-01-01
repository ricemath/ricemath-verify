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
%!     % Rust probe: max_abs_error=(4010000000000000,1); ULP maxima=(0,0).
%!     result = ricemath.verify.max_abs_error(x, 2 * x.');
%!     assert(result.value, cast(4, class(x))); assert(result.index, uint64(1));
%!     result = ricemath.verify.max_ulp_distance(x, x);
%!     assert(result.value, uint64(0)); assert(result.index, uint64(0));
%!     result = ricemath.verify.max_ulp_error(double(x), x);
%!     assert(result.value, 0); assert(result.index, uint64(0));
%!     % Rust probe: growth_fit=(3ff0000000000000,0); first_passing=Some(0).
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
%! for args = {{'l2_norm', ones(2)}, {'l1_norm', 1i}, {'l2_norm', single([])}, {'l1_norm', []}, ...
%!              {'first_passing', struct([]), 1, 1}, {'growth_fit', [], []}}
%!     try
%!         feval(['ricemath.verify.' args{1}{1}], args{1}{2:end});
%!         error('test:missing', 'Expected invalid input');
%!     catch fault
%!         assert(fault.identifier, 'ricemath:verify:invalid_input');
%!     end
%! end
%!test
%! % Given UTF-8 text and a file, when bound, then bytes are returned as a column.
%! assert(ricemath.verify.parse_f64('2.5'), 2.5);
%! assert(ricemath.verify.parse_f32('2.5'), single(2.5));
%! try
%!     ricemath.verify.parse_f64('');
%!     error('test:missing', 'Expected invalid input');
%! catch fault
%!     assert(fault.identifier, 'ricemath:verify:invalid_input');
%! end
%! table = ricemath.verify.parse_table(sprintf('a\tb\n1\t2\n'));
%! assert(table.columns, uint64(2)); assert(table.records, uint64(1));
%! path = tempname();
%! cleanup = onCleanup(@() delete(path));
%! fid = fopen(path, 'wb'); fwrite(fid, uint8([65; 10; 66])); fclose(fid);
%! assert(ricemath.verify.read_file(path), uint8([65; 10; 66]));
%!test
%! % Given score structs, when C calls the writer, then every emitted byte is retained.
%! tier = struct('kind', 1, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
%! cases = struct('index', uint64(0), 'input', 1, 'expected', 1, 'got', 1);
%! score = struct('tiers', [tier, tier, tier], 'axis', 0, 'lo', 0, 'hi', 2, 'cases', cases);
%! summary = ricemath.verify.write_summary(score);
%! assert(isa(summary, 'uint8')); assert(size(summary, 2), 1);
%! assert(~isempty(strfind(char(summary.'), 'cases=1')));
%! markdown = ricemath.verify.write_markdown('Sample', score);
%! assert(isa(markdown, 'uint8')); assert(size(markdown, 2), 1);
%! assert(~isempty(strfind(char(markdown.'), 'Sample')));
%!test
%! % Given the extended header, when queried, then only unsupported forms are skipped.
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! % The forms of this language come with its own task; each must have a plain C name.
%! header = fileread('capi/include/ricemath_verify.h');
%! forms = regexp(header, '(?m)^int32_t rm_verify_(\w+_(?:ratio|i64))\(', 'tokens');
%! forms = cellfun(@(entry) entry{1}, forms, 'UniformOutput', false);
%! for name = forms
%!     plain = regexprep(name{1}, '_(ratio|i64)$', '');
%!     assert(~isempty(strfind(header, ['rm_verify_' plain '('])));
%! end
%! % The other languages get the batch calls with a later task.
%! batches = regexp(header, '(?m)^int32_t rm_verify_(\w+_batch)\(', 'tokens');
%! batches = cellfun(@(entry) entry{1}, batches, 'UniformOutput', false);
%! assert(numel(batches), 5);
%! assert(sort(strsplit(strtrim(skipped))), ...
%!        sort([{'parse_expect', 'list', 'write_repr_f64', 'x_bin', 'error_bin'}, forms, batches]));
