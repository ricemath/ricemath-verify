function failures = run_tests()
    % RUN_TESTS Run all MATLAB/Octave binding tests and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice

    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for index = 1:numel(files)
        [passed, total] = test(fullfile(files(index).folder, files(index).name), 'normal');
        failures = failures + total - passed;
    end
end
