function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG Write ricemath-verify-<version>.tar.gz under out_dir; the tree is not changed.
    % Usage: tarball = build_pkg(out_dir, mex_file)
    % Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    text = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(text, '(?m)^Version:\s*(\S+)', 'tokens', 'once');
    name = ['ricemath-verify-' version{1}];
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    command = ['python3 -I ' fullfile(root, 'tools', 'matlab', 'gen_mex.py') ' --list'];
    [status, names] = system(command);
    if status ~= 0
        error('ricemath:verify:io', 'The function list could not be read');
    end
    lines = {'ricemath-verify >> ricemath-verify', 'Functions'};
    for entry = strsplit(strtrim(names))
        lines{end + 1} = ['ricemath.verify.' entry{1}]; %#ok<AGROW>
    end
    handle = fopen(fullfile(stage, 'INDEX'), 'w');
    fprintf(handle, '%s\n', lines{:});
    fclose(handle);
    tar_file = fullfile(out_dir, [name '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [name '.tar.gz']);
end
