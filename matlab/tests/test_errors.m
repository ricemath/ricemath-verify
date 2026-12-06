function test_errors()
    % TEST_ERRORS One error per fixture kind in the one- and two-output forms.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function check_kind(err, name, code)
%! assert(err.kind_name, name);
%! assert(err.status, double(code));
%! assert(ricemath.verify.error_kind_name(bitand(err.status, 255)), name);
%! assert(ischar(err.message) && ~isempty(err.message));
%!endfunction
%!function id = thrown(varargin)
%! id = '';
%! try
%!     feval(['ricemath.verify.' varargin{1}], varargin{2:end});
%! catch fault
%!     id = fault.identifier;
%! end
%!endfunction
%!test
%! % Given a non-finite argument, when called in both forms, then invalid_input names it.
%! assert(thrown('ulp_size', Inf), 'ricemath:verify:invalid_input');
%! [r, err] = ricemath.verify.ulp_size(Inf);
%! assert(isempty(r));
%! check_kind(err, 'invalid_input', 257);
%! assert(err.field, 'x');
%! assert(isfield(err, 'reason'));
%! assert(~isfield(err, 'index'));
%!test
%! % Given an overflowing difference, when called in both forms, then no_value is reported.
%! assert(thrown('abs_error', realmax, -realmax), 'ricemath:verify:no_value');
%! [r, err] = ricemath.verify.abs_error(realmax, -realmax);
%! assert(isempty(r));
%! assert(err.kind_name, 'no_value');
%! assert(bitand(err.status, 255), 2);
%!test
%! % Given an empty table, when parsed in both forms, then format holds the line number.
%! assert(thrown('parse_table', ''), 'ricemath:verify:format');
%! [r, err] = ricemath.verify.parse_table('');
%! assert(isempty(r));
%! check_kind(err, 'format', 3);
%! assert(err.index, uint64(1));
%!test
%! % Given a missing file, when read in both forms, then io is reported.
%! assert(thrown('read_file', 'tests/fixtures/missing.tsv'), 'ricemath:verify:io');
%! [r, err] = ricemath.verify.read_file('tests/fixtures/missing.tsv');
%! assert(isempty(r));
%! check_kind(err, 'io', 4);
%!test
%! % Given a valid call, when the second output is requested, then err is empty.
%! [r, err] = ricemath.verify.abs_error(1, 2);
%! assert(r, 1);
%! assert(isempty(err));
%! [r, err] = ricemath.verify.l2_norm([3, 4]);
%! assert(r, 5);
%! assert(isempty(err));
%!test
%! % Given a slice error with two outputs, when called, then it does not throw.
%! [r, err] = ricemath.verify.l2_norm([]);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! [r, err] = ricemath.verify.max_abs_error([1, 2], [1, 2, 3]);
%! assert(isempty(r));
%! assert(isstruct(err));
