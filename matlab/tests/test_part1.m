function test_part1()
    % TEST_PART1 Scalar gateway, broadcasting, errors and generated wrapper checks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given scalar inputs, when three modules run, then native Rust bits match.
%! % Expected bits come from the gate's single native Rust fixture_results run.
%! rows = strsplit(fileread(getenv('RICEMATH_VERIFY_RESULTS')), '\n');
%! names = {'ulp_size', 'abs_error', 'ulp_error'};
%! for name = names
%!     found = false;
%!     for row = rows
%!         cols = strsplit(row{1}, '\t');
%!         if numel(cols) < 7 || ~strcmp(cols{1}, name{1}) || ~strcmp(cols{2}, 'f64')
%!             continue;
%!         end
%!         if ~strcmp(cols{4}, '-')
%!             continue;
%!         end
%!         args = strsplit(cols{3}, ',');
%!         args = cellfun(@(s) typecast(sscanf(s(3:end), '%lx'), 'double'), ...
%!                        args, 'UniformOutput', false);
%!         got = feval(['ricemath.verify.' name{1}], args{:});
%!         assert(typecast(got, 'uint64'), uint64(sscanf(cols{6}, '%lu')));
%!         found = true;
%!         break;
%!     end
%!     assert(found);
%! end

%!test
%! % Given a column and row, when broadcast, then the rectangular shape is kept.
%! assert(ricemath.verify.abs_error([1; 2], [2, 3, 4]), [1, 2, 3; 0, 1, 2]);
%! assert(isa(ricemath.verify.ulp_size(single(1)), 'single'));
%! assert(typecast(ricemath.verify.ulp_size(single(1)), 'uint32'), uint32(872415232));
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
%!     assert(exist(['ricemath.verify.' name{1}], 'file'), 2);
%! end
%! cargo = fileread('Cargo.toml');
%! version = regexp(cargo, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.verify.version(), version{1});
