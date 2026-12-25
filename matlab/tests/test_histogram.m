function test_histogram()
    % TEST_HISTOGRAM Compare the histogram functions with tests/data/histogram_merge.tsv.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function c = hist_cases(text, ty)
%! % Decode 'x:ulps,...' into a case struct vector; '-' is empty and 'none' is no distance.
%! c = struct('x', {}, 'ulps', {}, 'present', {});
%! if strcmp(text, '-')
%!     return
%! end
%! items = strsplit(text, ',');
%! for k = 1:numel(items)
%!     pair = strsplit(items{k}, ':');
%!     none = strcmp(pair{2}, 'none');
%!     ulps = uint64(0);
%!     if ~none
%!         ulps = uint64(str2double(pair{2}));
%!     end
%!     c(k) = struct('x', str2double(pair{1}), 'ulps', ulps, 'present', double(~none));
%! end
%!endfunction
%!function a = hist_axis(hi, ty)
%! if strcmp(ty, 'f32')
%!     a = struct('kind', 0, 'lo', single(0), 'hi', single(hi));
%! else
%!     a = struct('kind', 0, 'lo', 0, 'hi', hi);
%! end
%!endfunction
%!function text = counts_text(v)
%! text = strjoin(arrayfun(@(x) sprintf('%d', x), double(v), 'UniformOutput', false), ',');
%!endfunction
%!test
%! % Given each row of tests/data/histogram_merge.tsv, when the function runs in f64 and f32,
%! % then the result equals the value column, or the error names the same argument.
%! lines = strsplit(strtrim(fileread('tests/data/histogram_merge.tsv')), "\n");
%! rows = 0;
%! errors = 0;
%! for index = 1:numel(lines)
%!     if lines{index}(1) == '#' || strncmp(lines{index}, 'function', 8)
%!         continue
%!     end
%!     f = strsplit(lines{index}, "\t");
%!     parts = strsplit(f{3}, '|');
%!     a = parts{1};
%!     b = '';
%!     if numel(parts) > 1
%!         b = parts{2};
%!     end
%!     for ty = {'f64', 'f32'}
%!         t = ty{1};
%!         axis = hist_axis(4, t);
%!         switch f{1}
%!             case 'merge_histograms'
%!                 hi = 4;
%!                 if ~strcmp(f{4}, '-')
%!                     hi = 8;
%!                 end
%!                 args = {axis, hist_cases(a, t), hist_axis(hi, t), hist_cases(b, t)};
%!             case 'histogram_total'
%!                 args = {axis, hist_cases(a, t)};
%!             case 'error_quantile'
%!                 q = strsplit(b, '/');
%!                 args = {axis, hist_cases(a, t), str2double(q{1}), str2double(q{2})};
%!                 if str2double(q{2}) > 2^53
%!                     continue  % A MATLAB double cannot hold the 64-bit denominator exactly.
%!                 end
%!         end
%!         [r, err] = feval(['ricemath.verify.' f{1}], args{:});
%!         if strcmp(f{4}, '-')
%!             assert(isempty(err), lines{index});
%!             switch f{1}
%!                 case 'merge_histograms'
%!                     got = counts_text(r);
%!                 case 'histogram_total'
%!                     got = sprintf('%d', r);
%!                 otherwise
%!                     got = 'none';
%!                     if r.present
%!                         got = sprintf('%d', r.value);
%!                     end
%!             end
%!             assert(got, f{5}, lines{index});
%!         else
%!             want = strsplit(f{4}, ':');
%!             assert(isempty(r), lines{index});
%!             assert(err.kind_name, 'invalid_input', lines{index});
%!             assert(err.field, want{2}, lines{index});
%!             errors = errors + 1;
%!         end
%!     end
%!     rows = rows + 1;
%! end
%! assert(rows, 38);
%! assert(errors, 8);
%!test
%! % Given an unequal axis, when merge_histograms is called, then it raises invalid_input.
%! try
%!     ricemath.verify.merge_histograms(hist_axis(4, 'f64'), hist_cases('0.5:1', 'f64'), ...
%!                                      hist_axis(8, 'f64'), hist_cases('1.5:2', 'f64'));
%!     error('test:none', 'Expected a failure');
%! catch fault
%!     assert(fault.identifier, 'ricemath:verify:invalid_input');
%! end
