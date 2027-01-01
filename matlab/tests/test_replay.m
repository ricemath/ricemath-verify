function test_replay()
    % TEST_REPLAY Replay every bound fixture row of the native transcript through the wrappers.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function names = wasm_names()
%! names = {'class', 'class_match', 'abs_error', 'rel_error', 'ulp_distance', 'ulp_size', ...
%!          'parse_f64', 'ulp_error', 'signed_ulp_error', 'max_ulp_error', 'parse_table', ...
%!          'read_file', 'check', 'first_passing', 'min_abs', 'min_rel', 'growth_fit', ...
%!          'write_summary', 'write_markdown', 'l2_norm', 'l1_norm', 'rel_l2_error', ...
%!          'rel_max_error', 'max_abs_error', 'rel_l1_error', 'max_ulp_distance', 'list', ...
%!          'parse_expect', 'parse_f32', 'write_repr_f64', 'error_bin', 'x_bin', ...
%!          'write_repr_f32', 'merge_histograms', 'histogram_total', 'error_quantile'};
%!endfunction
%!function reasons = excluded()
%! % Operations without a MATLAB wrapper, with the reason.
%! none = 'borrowed text slices require a dedicated list adapter';
%! merged = 'replayed by test_histogram.m from tests/data/histogram_merge.tsv';
%! reasons = struct('list', none, 'write_repr_f32', 'binary32 repr has a separate transcript', ...
%!                  'merge_histograms', merged, 'histogram_total', merged, ...
%!                  'error_quantile', merged);
%!endfunction
%!function lines = read_rows(path)
%! if isempty(path)
%!     error('test_replay:unset', 'RICEMATH_VERIFY_RESULTS is not set; run the gate step first');
%! end
%! lines = strsplit(strtrim(fileread(path)), "\n");
%!endfunction
%!function v = slots(text)
%! % Decode a comma list of 16-digit hex words to doubles by bits; '-' is empty.
%! if strcmp(text, '-')
%!     v = zeros(1, 0);
%!     return
%! end
%! words = reshape(strrep(text, ',', ''), 16, []);
%! hi = uint64(hex2dec(words(1:8, :).'));
%! lo = uint64(hex2dec(words(9:16, :).'));
%! v = typecast(reshape(bitor(bitshift(hi, 32), lo), 1, []), 'double');
%!endfunction
%!function v = typed(v, ty)
%! if strcmp(ty, 'f32')
%!     v = single(v);
%! end
%!endfunction
%!function t = tier(a)
%! t = struct('kind', a(1), 'abs', a(2), 'rel', a(3), 'ulps', typecast(a(4), 'uint64'));
%!endfunction
%!function s = score(a, ty)
%! % Three tiers, then axis kind with two bounds, then cases of four slots.
%! tiers = struct('kind', {}, 'abs', {}, 'rel', {}, 'ulps', {});
%! for k = 0:2
%!     tiers(k + 1) = tier(a(4 * k + (1:4)));
%! end
%! rest = a(13:end);
%! cases = struct('index', {}, 'input', {}, 'expected', {}, 'got', {});
%! for k = 1:numel(rest(4:end)) / 4
%!     c = rest(4 * k - 3 + 3:4 * k + 3);
%!     cases(k) = struct('index', uint64(c(1)), 'input', c(2), ...
%!                       'expected', typed(c(3), ty), 'got', typed(c(4), ty));
%! end
%! s = struct('tiers', tiers, 'axis', rest(1), 'lo', rest(2), 'hi', rest(3), 'cases', cases);
%!endfunction
%!function args = decode(name, a, ty)
%! % Rebuild the wrapper arguments from the flattened transcript slots.
%! switch name
%!     case {'class', 'ulp_size'}
%!         args = {typed(a(1), ty)};
%!     case {'class_match', 'abs_error', 'rel_error', 'min_abs', 'min_rel', 'ulp_distance'}
%!         args = {typed(a(1), ty), typed(a(2), ty)};
%!     case {'ulp_error', 'signed_ulp_error'}
%!         args = {a(1), typed(a(2), ty)};
%!     case {'parse_f64', 'parse_f32', 'parse_table', 'read_file', 'parse_expect'}
%!         args = {char(a)};
%!     case 'check'
%!         args = {tier(a(1:4)), typed(a(5), ty), typed(a(6), ty)};
%!     case 'first_passing'
%!         tiers = struct('kind', {}, 'abs', {}, 'rel', {}, 'ulps', {});
%!         for k = 1:(numel(a) - 2) / 4
%!             tiers(k) = tier(a(4 * k - 1:4 * k + 2));
%!         end
%!         args = {tiers, typed(a(1), ty), typed(a(2), ty)};
%!     case 'max_ulp_error'
%!         n = a(1);
%!         args = {a(2:1 + n), typed(a(2 + n:end), ty)};
%!     case {'growth_fit', 'rel_l2_error', 'rel_max_error', 'max_abs_error', ...
%!           'rel_l1_error', 'max_ulp_distance'}
%!         n = a(1);
%!         args = {typed(a(2:1 + n), ty), typed(a(2 + n:end), ty)};
%!     case {'l2_norm', 'l1_norm'}
%!         args = {typed(a, ty)};
%!     case 'error_bin'
%!         args = {a(1), typecast(a(2), 'uint64'), a(3)};
%!     case 'x_bin'
%!         args = {struct('kind', a(1), 'lo', a(2), 'hi', a(3)), a(4), a(5)};
%!     case 'write_repr_f64'
%!         args = {a(1)};
%!     case 'write_summary'
%!         args = {score(a, ty)};
%!     case 'write_markdown'
%!         n = a(1);
%!         args = {char(a(2:1 + n)), score(a(2 + n:end), ty)};
%!     otherwise
%!         error('test_replay:decode', 'No decoder for %s', name);
%! end
%!endfunction
%!function out = encode(name, r)
%! % Flatten a wrapper result to the transcript slots (doubles carrying the bits).
%! switch name
%!     case {'ulp_distance'}
%!         out = [typecast(uint64(r.out), 'double'), double(r.present)];
%!     case 'max_ulp_error'
%!         out = [r.value, double(r.index)];
%!     case 'parse_expect'
%!         out = double(r.kind);
%!         if r.kind == 2
%!             out = [out, double(r.name(:).')];
%!         elseif r.kind == 3
%!             out = [out, double(r.line)];
%!         end
%!     case 'x_bin'
%!         out = [double(r.kind), double(r.index)];
%!     case 'parse_table'
%!         out = double([r.columns, r.header, r.records]);
%!     case 'first_passing'
%!         out = [double(r.value), double(r.present)];
%!     case 'growth_fit'
%!         out = [double(r.exponent), double(r.intercept)];
%!     case 'max_abs_error'
%!         out = [double(r.value), double(r.index)];
%!     case 'max_ulp_distance'
%!         out = [typecast(uint64(r.value), 'double'), double(r.index)];
%!     case {'read_file', 'write_summary', 'write_markdown'}
%!         out = double(r(:).');
%!     otherwise
%!         out = double(r(:).');
%! end
%!endfunction
%!function row = replay_one(name, cols)
%! % Return the wrapper status, output slots and detail for one transcript row.
%! args = decode(name, slots(cols{5}), cols{2});
%! [r, err] = feval(['ricemath.verify.' name], args{:});
%! row = struct('status', 0, 'out', zeros(1, 0), 'detail', '-');
%! if isempty(err)
%!     row.out = encode(name, r);
%!     return
%! end
%! row.status = err.status;
%! if isfield(err, 'field') && ~isempty(err.field)
%!     row.detail = err.field;
%! end
%!endfunction
%!test
%! % Given RICEMATH_VERIFY_RESULTS unset, when the rows are read, then the message names it.
%! try
%!     read_rows('');
%!     error('test:missing', 'Expected a failure');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'RICEMATH_VERIFY_RESULTS')));
%! end
%!test
%! % Given the fixture results file, when replayed, then status, bits and detail all match.
%! tic;
%! lines = read_rows(getenv('RICEMATH_VERIFY_RESULTS'));
%! names = wasm_names();
%! skip = excluded();
%! seen = false(1, numel(names));
%! skipped = zeros(1, numel(names));
%! replayed = 0;
%! moved = 0;
%! differences = {};
%! stated = -1;
%! for index = 1:numel(lines)
%!     if strncmp(lines{index}, 'END ', 4)
%!         stated = str2double(lines{index}(5:end));
%!         continue
%!     end
%!     cols = strsplit(lines{index}, "\t");
%!     assert(numel(cols), 8, 'R line needs 8 columns');
%!     slot = str2double(cols{3}) + 1;
%!     name = names{slot};
%!     seen(slot) = true;
%!     if isfield(skip, name)
%!         skipped(slot) = skipped(slot) + 1;
%!         continue
%!     end
%!     try
%!         got = replay_one(name, cols);
%!         want = slots(cols{6});
%!         want_status = str2double(cols{7});
%!         moved = moved + (got.status ~= want_status);
%!         same = bitand(got.status, 255) == bitand(want_status, 255) && ...
%!                strcmp(got.detail, cols{8}) && ...
%!                isequal(typecast(got.out, 'uint64'), typecast(want, 'uint64'));
%!     catch fault
%!         same = false;
%!         fprintf('line %d (%s): %s\n', index, name, fault.message);
%!     end
%!     replayed = replayed + 1;
%!     if ~same
%!         differences{end + 1} = sprintf('line %d (%s)', index, name); %#ok<AGROW>
%!     end
%! end
%! fprintf('replayed %d rows, excluded %d rows, %d differences, END %d, %.1f s\n', ...
%!         replayed, sum(skipped), numel(differences), stated, toc);
%! for slot = find(skipped)
%!     fprintf('excluded %s: %d rows: %s\n', names{slot}, skipped(slot), skip.(names{slot}));
%! end
%! fprintf('rows whose parameter position in the status differs from the transcript: %d\n', moved);
%! fprintf('first differences: %s\n', strjoin(differences(1:min(10, end)), '; '));
%! assert(stated, replayed + sum(skipped), 'END count differs from the R lines');
%! for slot = 1:numel(names)
%!     assert(seen(slot) || isfield(skip, names{slot}), ['no line for ' names{slot}]);
%! end
%! assert(numel(differences), 0);
