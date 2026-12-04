function test_part1()
    % TEST_PART1 Scalar gateway, broadcasting, errors and generated wrapper checks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function bits = native_bits(text)
%! bits = bitor(bitshift(uint64(hex2dec(text(1:8))), 32), uint64(hex2dec(text(9:16))));
%!endfunction
%!test
%! % Given scalar inputs, when three modules run, then native Rust bits match.
%! % Expected bits come from the gate's single native Rust fixture_results run.
%! rows = fileread(getenv('RICEMATH_VERIFY_RESULTS'));
%! names = {'ulp_size', 'abs_error', 'ulp_error'};
%! ids = {'5', '2', '7'};
%! for index = 1:numel(names)
%!     row = regexp(rows, ['(?m)^R\tf64\t' ids{index} '\t[^\n]*\t0\t-$'], 'match', 'once');
%!     assert(~isempty(row));
%!     cols = strsplit(row, '\t');
%!     args = cellfun(@(s) typecast(native_bits(s), 'double'), strsplit(cols{5}, ','), ...
%!                    'UniformOutput', false);
%!     got = feval(['ricemath.verify.' names{index}], args{:});
%!     assert(typecast(got, 'uint64'), native_bits(cols{6}));
%! end
%!test
%! % Given a column and row, when broadcast, then the rectangular shape is kept.
%! assert(ricemath.verify.abs_error([1; 2], [2, 3, 4]), [1, 2, 3; 0, 1, 2]);
%! assert(isa(ricemath.verify.ulp_size(single(1)), 'single'));
%! assert(isempty(ricemath.verify.abs_error(zeros(0, 3), 1)));
%!test
%! % Given invalid input, when called, then the C kind is the exception identifier.
%! try
%!     ricemath.verify.rel_error(0, 1);
%!     error('test:missing', 'Expected an invalid input error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:verify:invalid_input');
%! end
%!test
%! % Given the generated list, when inspected, then every name has a wrapper.
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(strsplit(strtrim(names))), sort(ricemath_verify_mex('functions')));
%! for name = strsplit(strtrim(names))
%!     assert(exist(fullfile('matlab/generated/+ricemath/+verify', [name{1} '.m']), 'file'), 2);
%! end
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.verify.version(), version{1});
%!test
%! % Given optional and tolerance results, when broadcast, then C fields and types survive.
%! result = ricemath.verify.ulp_distance([1, NaN], [1, 2]);
%! assert(result.out, uint64([0, 0]));
%! assert(result.present, int32([1, 0]));
%! tolerance = struct('kind', 1, 'abs', 0, 'rel', 0, 'ulps', uint64(0));
%! assert(ricemath.verify.check(tolerance, single([1, 2]), single(1)), int32([1, 0]));
%! assert(ricemath.verify.error_kind(257), 1);
%! assert(ricemath.verify.error_kind_name(257), 'invalid_input');
%! assert(ricemath.verify.class(-0.0) ~= ricemath.verify.class(0.0));
%!test
%! % Given a changed or stale generated file, when checked, then a diff rejects it.
%! root = tempname();
%! cleanup = onCleanup(@() rmdir(root, 's'));
%! mkdir(fullfile(root, 'tools', 'matlab')); mkdir(fullfile(root, 'capi', 'include'));
%! mkdir(fullfile(root, 'matlab'));
%! copyfile('tools/matlab/gen_mex.py', fullfile(root, 'tools', 'matlab'));
%! copyfile('capi/include/ricemath_verify.h', fullfile(root, 'capi', 'include'));
%! copyfile('matlab/generated', fullfile(root, 'matlab', 'generated'));
%! command = sprintf('python3 -I "%s" --check', fullfile(root, 'tools/matlab/gen_mex.py'));
%! [status, text] = system(command); assert(status, 0);
%! file = fullfile(root, 'matlab/generated/miss_hit.cfg');
%! fid = fopen(file, 'a'); fprintf(fid, '# changed\n'); fclose(fid);
%! [status, text] = system(command); assert(status, 1); assert(~isempty(strfind(text, '@@')));
%! [status, text] = system(strrep(command, ' --check', '')); assert(status, 0);
%! fid = fopen(fullfile(root, 'matlab/generated/stale.m'), 'w'); fclose(fid);
%! [status, text] = system(command); assert(status, 1); assert(~isempty(strfind(text, 'stale.m')));
%!test
%! % Given incompatible shapes, when broadcast fails, then the binding reports invalid_input.
%! try
%!     ricemath.verify.abs_error(ones(2, 3), ones(3, 2));
%!     error('test:missing', 'Expected a shape error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:verify:invalid_input');
%! end
