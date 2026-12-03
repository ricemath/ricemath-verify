package Math::RiceMath::Verify::Test::Dist;

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
use Test2::V0;

my $dist = File::Spec->catdir( $Bin, q{..} );

sub read_lines {
    my ($path) = @_;
    open my $input, q{<}, $path or croak "Cannot open $path: $!";
    my @lines = <$input>;
    close $input or croak "Cannot close $path: $!";
    return @lines;
}

# Given the source dist, when its manifest is read, then both file sets agree.
my @manifest = read_lines( File::Spec->catfile( $dist, q{MANIFEST} ) );
chomp @manifest;
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist,
);
is( [ sort @files ], [ sort @manifest ], q{MANIFEST lists every distribution file} );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "MANIFEST entry exists: $file" );
}

# Given the module, when loaded, then its version equals the Cargo package version.
require Math::RiceMath::Verify;
pass(q{Module loads});
my @cargo = read_lines( File::Spec->catfile( $dist, q{..}, q{Cargo.toml} ) );
my ($version) = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () } @cargo;
ok( defined $version, q{Cargo package version is present} );
is( $Math::RiceMath::Verify::VERSION, $version, q{Perl and Cargo versions agree} );

done_testing;

1;
