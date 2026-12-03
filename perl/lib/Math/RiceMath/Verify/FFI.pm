package Math::RiceMath::Verify::FFI;

use 5.020;
use strict;
use warnings;

use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Verify::Error ();

our $VERSION = '0.1.0';

# Layouts follow capi/include/ricemath_verify.h field by field.
## no critic (Modules::ProhibitMultiplePackages) -- the record classes belong with their layouts
{

    package Math::RiceMath::Verify::FFI::Detail;
    use FFI::Platypus::Record qw(record_layout_1);
    record_layout_1(
        int32         => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}

{

    package Math::RiceMath::Verify::FFI::UlpMaximum;
    use FFI::Platypus::Record qw(record_layout_1);
    record_layout_1( double => 'value', size_t => 'index' );
}

my $ffi;

sub library_path {
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root   = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), ( q{..} ) x 6 );
    my $built  = File::Spec->catfile( $root, 'target', 'release', "libricemath_verify_capi.$suffix" );
    my $env    = $ENV{RICEMATH_VERIFY_LIB};
    return $env if defined $env && length $env && -f $env;
    return $built if -f $built;
    my $named = defined $env && length $env ? $env : '(unset)';
    Math::RiceMath::Verify::Error::LibraryNotFound->throw(
        reason => "library not found: RICEMATH_VERIFY_LIB=$named; built library $built",
        field  => 'RICEMATH_VERIFY_LIB',
    );
    return;
}

sub platypus {
    return $ffi if defined $ffi;
    my $new = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    $new->type( 'record(Math::RiceMath::Verify::FFI::Detail)'     => 'detail_t' );
    $new->type( 'record(Math::RiceMath::Verify::FFI::UlpMaximum)' => 'ulp_maximum_t' );
    $ffi = $new;
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Verify::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

This module is internal. It finds the C library and declares the record types.
The library is the file named by C<RICEMATH_VERIFY_LIB>, else
C<target/release/libricemath_verify_capi.so> (C<.dylib> on macOS) under the
repository root. When neither exists it throws
C<Math::RiceMath::Verify::Error::LibraryNotFound>.

=head1 FUNCTIONS

=over 4

=item library_path

The path of the C library.

=item platypus

The shared FFI::Platypus object, made on first use.

=back

=head1 LICENSE

MIT OR Apache-2.0. You may use this software under either license.

=cut
