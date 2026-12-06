package Math::RiceMath::Verify::FFI;

use 5.020;
use strict;
use warnings;

use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Verify::Error ();

our $VERSION = '0.1.0';

# Layouts follow capi/include/ricemath_verify.h field by field.
# FFI::Platypus loads on first use, so the modules compile without it.
## no critic (Modules::ProhibitMultiplePackages) -- the record classes belong with their layouts
sub declare_records {
    require FFI::Platypus::Record;
    {

        package Math::RiceMath::Verify::FFI::Detail;
        FFI::Platypus::Record::record_layout_1(
            sint32        => 'code',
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
        FFI::Platypus::Record::record_layout_1( double => 'value', size_t => 'index' );
    }
    return 1;
}

my $ffi;

sub library_path {
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $root   = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), (q{..}) x 5 );
    my $built
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_verify_capi.$suffix" );
    my $env = $ENV{RICEMATH_VERIFY_LIB};
    return $env   if defined $env && length $env && -f $env;
    return $built if -f $built;
    my $named = $env // '(unset)';
    return Math::RiceMath::Verify::Error::LibraryNotFound->throw(
        reason => "library not found: RICEMATH_VERIFY_LIB=$named; built library $built",
        field  => 'RICEMATH_VERIFY_LIB',
    );
}

sub platypus {
    return $ffi if defined $ffi;
    require FFI::Platypus;
    FFI::Platypus->VERSION(2.00);
    declare_records();
    my $new = FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    $new->type( 'record(Math::RiceMath::Verify::FFI::Detail)*'     => 'detail_t' );
    $new->type( 'record(Math::RiceMath::Verify::FFI::UlpMaximum)*' => 'ulp_maximum_t' );
    $ffi = $new;
    return $ffi;
}

1;

__END__

=head1 NAME

Math::RiceMath::Verify::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal. Finds the C library (C<RICEMATH_VERIFY_LIB>, else
C<target/release/libricemath_verify_capi.so> under the repository root) and
declares the record types. When neither exists it throws
C<Math::RiceMath::Verify::Error::LibraryNotFound>.

=cut
