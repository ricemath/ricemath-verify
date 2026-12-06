function test_pkg()
    % TEST_PKG Build the Octave package, install it in a temporary prefix and call it.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function remove_all(varargin)
%! for index = 1:numel(varargin)
%!     if exist(varargin{index}, 'dir')
%!         rmdir(varargin{index}, 's');
%!     end
%! end
%!endfunction
%!function files = tree_files()
%! [~, files] = system('find matlab -type f | sort');
%!endfunction
%!test
%! % Given build_pkg, when installed from a temporary prefix, then it loads and the tree is kept.
%! mex_file = which('ricemath_verify_mex');
%! assert(~isempty(mex_file));
%! before = tree_files();
%! out_dir = tempname();
%! prefix = tempname();
%! mkdir(out_dir);
%! mkdir(prefix);
%! old_path = path();
%! old_prefix = pkg('prefix');
%! old_list = pkg('local_list');
%! cleanup = onCleanup(@() remove_all(out_dir, prefix));
%! restore = onCleanup(@() path(old_path));
%! tarball = build_pkg(out_dir, mex_file);
%! assert(exist(tarball, 'file'), 2);
%! pkg('prefix', fullfile(prefix, 'pkgs'), fullfile(prefix, 'arch'));
%! pkg('local_list', fullfile(prefix, 'octave_packages'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-verify');
%! assert(strncmp(which('ricemath_verify_call'), prefix, numel(prefix)));
%! assert(ricemath.verify.abs_error(1, 3), 2);
%! pkg('unload', 'ricemath-verify');
%! pkg('uninstall', 'ricemath-verify');
%! pkg('prefix', old_prefix);
%! pkg('local_list', old_list);
%! assert(tree_files(), before);
