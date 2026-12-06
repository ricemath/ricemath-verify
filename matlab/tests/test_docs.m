function test_docs()
    % TEST_DOCS Keep docs/matlab.md equal to the example and the function list.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function lines = block_after(text, fence, marker)
%! start = strfind(text, marker);
%! assert(~isempty(start), ['Missing marker: ' marker]);
%! rest = text(start(1) + numel(marker):end);
%! body = regexp(rest, ['(?s)```' fence '\n(.*?)```'], 'tokens', 'once');
%! assert(~isempty(body), ['Missing ' fence ' block']);
%! lines = strsplit(strtrim(body{1}), "\n");
%!endfunction
%!test
%! % Given the example, when run, then each output line equals the line of the document.
%! doc = fileread('docs/matlab.md');
%! expected = block_after(doc, 'text', '<!-- expected output of matlab/examples/example.m -->');
%! got = strsplit(strtrim(evalc("source('matlab/examples/example.m')")), "\n");
%! assert(numel(got), numel(expected));
%! for index = 1:numel(got)
%!     assert(got{index}, expected{index}, sprintf('docs/matlab.md output line %d', index));
%! end
%!test
%! % Given the document, when compared with the script, then the matlab block is equal.
%! doc = fileread('docs/matlab.md');
%! script = strtrim(fileread('matlab/examples/example.m'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! head = doc(1:strfind(doc, marker)(1) - 1);
%! shown = regexp(head, '(?s)```matlab\n(.*?)```[^`]*$', 'tokens', 'once');
%! assert(~isempty(shown));
%! assert(strtrim(shown{1}), script);
%!test
%! % Given the generated list, when the document is read, then it names every function.
%! doc = fileread('docs/matlab.md');
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(~isempty(strfind(doc, ['`' name{1} '`'])), ['Not in docs/matlab.md: ' name{1}]);
%! end
