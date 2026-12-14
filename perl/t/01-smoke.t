package main;
use 5.020;
use strict;
use warnings;
use Carp       qw(croak);
use File::Path qw(make_path);
use File::Spec;
use File::Temp             qw(tempdir);
use Math::RiceMath::Verify ();
use Test2::V0;
use version ();

# Given the release module, when parsed, then the strict version is v0.1.1.
is( $Math::RiceMath::Verify::VERSION, 'v0.1.1', 'release version' );
ok( version::is_strict($Math::RiceMath::Verify::VERSION), 'strict CPAN version' );

# Given each platform, when filenames are selected, then native suffixes and DLL order agree.
for my $case (
    [ MSWin32 => [qw(ricemath_verify_capi.dll libricemath_verify_capi.dll)] ],
    [ darwin  => ['libricemath_verify_capi.dylib'] ],
    [ linux   => ['libricemath_verify_capi.so'] ],
    )
{
    is( [ Math::RiceMath::Verify::platform_libraries( $case->[0] ) ], $case->[1], $case->[0] );
}

my $temp = tempdir( CLEANUP => 1, TMPDIR => 1 );

sub touch_library {
    my (@parts) = @_;
    my $name    = pop @parts;
    my $dir     = File::Spec->catdir( $temp, @parts );
    make_path($dir);
    my $path = File::Spec->catfile( $dir, $name );
    open my $file, '>', $path or croak "Cannot create $path: $!";
    close $file or croak "Cannot close $path: $!";
    return $path;
}

# Given all discovery routes, when earlier files disappear, then the next route wins.
{
    local $ENV{RICEMATH_VERIFY_LIB} = q{};
    my @alien;
    my @check;
    my $mock = mock 'Math::RiceMath::Verify' => (
        override => [
            _alien_libraries => sub { return @alien },
            _check_libraries => sub { return @check }
        ],
    );
    my $name   = 'libricemath_verify_capi.so';
    my $share  = touch_library( 'inc',    'auto', 'share', 'dist', 'Math-RiceMath-Verify', $name );
    my $system = touch_library( 'system', $name );
    my $repo   = touch_library( 'repo',   'target', 'release', $name );
    my %paths  = (
        os   => 'linux',
        inc  => [ File::Spec->catdir( $temp, 'inc' ) ],
        dirs => [ File::Spec->catdir( $temp, 'system' ) ],
        root => File::Spec->catdir( $temp, 'repo' )
    );
    my $override = touch_library( 'override', $name );
    @alien = ( touch_library( 'alien', $name ) );
    @check = ( touch_library( 'check', $name ) );
    local $ENV{RICEMATH_VERIFY_LIB} = $override;
    is( Math::RiceMath::Verify::library_path(%paths), $override, 'environment first' );
    local $ENV{RICEMATH_VERIFY_LIB} = "$override.missing";
    my $error = dies { Math::RiceMath::Verify::library_path(%paths) };
    isa_ok( $error, ['Math::RiceMath::Verify::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_VERIFY_LIB/msx, 'missing override names variable' );
    like( "$error", qr{https://github[.]com/ricemath/ricemath-verify/releases}msx, 'release help' );
    local $ENV{RICEMATH_VERIFY_LIB} = q{};
    is( Math::RiceMath::Verify::library_path(%paths), $alien[0], 'Alien before share' );
    @alien = ("$override.missing");
    is( Math::RiceMath::Verify::library_path(%paths), $share, 'share before CheckLib' );
    $paths{inc} = [];
    is( Math::RiceMath::Verify::library_path(%paths), $check[0], 'CheckLib before system' );
    @check = ("$override.missing");
    is( Math::RiceMath::Verify::library_path(%paths), $system, 'system before repo' );
    $paths{dirs} = [];
    is( Math::RiceMath::Verify::library_path(%paths), $repo, 'repo fallback' );
    $paths{root} = File::Spec->catdir( $temp, 'absent' );
    $error = dies { Math::RiceMath::Verify::library_path(%paths) };
    isa_ok( $error, ['Math::RiceMath::Verify::Error::LibraryNotFound'] );
    like( "$error", qr/\Q$name\E/msx, 'missing library names platform file' );
    like( "$error", qr{https://github[.]com/ricemath/ricemath-verify/releases}msx, 'release help' );
    $paths{os}   = 'MSWin32';
    $paths{inc}  = [ sub { croak 'INC hooks are not directories' } ];
    $paths{dirs} = [ File::Spec->catdir( $temp, 'windows' ) ];
    my $dll = touch_library( 'windows', 'libricemath_verify_capi.dll' );
    is( Math::RiceMath::Verify::library_path(%paths), $dll, 'alternate DLL filename' );
    $dll = touch_library( 'windows', 'ricemath_verify_capi.dll' );
    is( Math::RiceMath::Verify::library_path(%paths), $dll, 'primary DLL wins' );
}

# Given optional modules, when available or failing, then discovery returns only their paths.
{
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local $INC{'FFI/CheckLib.pm'}   = __FILE__;
    my $alien
        = mock 'Alien::RiceMath' => ( add => [ dynamic_libs => sub { return ('alien-path') } ], );
    my $check = mock 'FFI::CheckLib' => (
        ( FFI::CheckLib->can('find_lib') ? 'override' : 'add' ) => [
            find_lib => sub {
                is( [@_], [ lib => 'ricemath_verify_capi' ], 'CheckLib library name' );
                return ('check-path');
            }
        ],
    );
    is( [ Math::RiceMath::Verify->can('_alien_libraries')->() ], ['alien-path'], 'optional Alien' );
    is( [ Math::RiceMath::Verify->can('_check_libraries')->() ],
        ['check-path'], 'optional CheckLib' );
}

# Given environment search paths, when split, then platform separators and directory order agree.
{
    local $ENV{LD_LIBRARY_PATH}   = '/first:/second';
    local $ENV{DYLD_LIBRARY_PATH} = '/third';
    local $ENV{PATH}              = 'C:\first;D:\second';
    is( [ Math::RiceMath::Verify->can('_system_dirs')->('linux') ],
        [qw(/first /second /third /usr/local/lib /usr/lib /opt/homebrew/lib)],
        'Unix search paths'
    );
    is( [ Math::RiceMath::Verify->can('_system_dirs')->('MSWin32') ],
        [ 'C:\first', 'D:\second', qw(/usr/local/lib /usr/lib /opt/homebrew/lib) ],
        'Windows search paths'
    );
}

# Given an installed native library, when public functions run, then core results agree.
my $library = eval { Math::RiceMath::Verify::FFI::library_path() };
if ( defined $library ) {
    is( Math::RiceMath::Verify::abs_error( 1, 1.25 ), 0.25, 'absolute error' );
    is( Math::RiceMath::Verify::ulp_distance( 1, 1 ), 0,    'equal ULP distance' );
    is( Math::RiceMath::Verify::l2_norm( [ 3, 4 ] ),  5,    'vector norm' );
}
else {
    my $error = $@;
    isa_ok( $error, ['Math::RiceMath::Verify::Error::LibraryNotFound'] );
    diag("Live FFI calls skipped: $error");
SKIP: { skip( 'native library is not installed', 3 ); }
}
done_testing();
1;
