package Math::RiceMath::Verify::FFI;
use 5.020;
use strict;
use warnings;
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Verify::Error ();
our $VERSION = '0.1.0';

sub score_layout {
    my ($precision) = @_;
    return (
        (   map {
                my $i = $_;
                (   sint32     => "kind$i",
                    $precision => "abs$i",
                    $precision => "rel$i",
                    uint64     => "ulps$i"
                )
            } 0 .. 2
        ),
        sint32 => 'axis',
        double => 'lo',
        double => 'hi',
        opaque => 'cases',
        size_t => 'len'
    );
}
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
    {

        package Math::RiceMath::Verify::FFI::Tolerance;
        FFI::Platypus::Record::record_layout_1(
            sint32 => "kind",
            double => "abs",
            double => "rel",
            uint64 => "ulps"
        );
    }
    {

        package Math::RiceMath::Verify::FFI::Tolerance32;
        FFI::Platypus::Record::record_layout_1(
            sint32 => "kind",
            float  => "abs",
            float  => "rel",
            uint64 => "ulps"
        );
    }
    {

        package Math::RiceMath::Verify::FFI::Case;
        FFI::Platypus::Record::record_layout_1(
            size_t => "index",
            double => "input",
            double => "expected",
            double => "got"
        );
    }
    {

        package Math::RiceMath::Verify::FFI::Case32;
        FFI::Platypus::Record::record_layout_1(
            size_t => "index",
            double => "input",
            float  => "expected",
            float  => "got"
        );
    }
    {

        package Math::RiceMath::Verify::FFI::Tier;
        FFI::Platypus::Record::record_layout_1( size_t => "value", sint32 => "present" );
    }
    {

        package Math::RiceMath::Verify::FFI::Growth;
        FFI::Platypus::Record::record_layout_1( double => "exponent", double => "intercept" );
    }
    {

        package Math::RiceMath::Verify::FFI::Growth32;
        FFI::Platypus::Record::record_layout_1( float => "exponent", float => "intercept" );
    }
    {

        package Math::RiceMath::Verify::FFI::AbsMaximum;
        FFI::Platypus::Record::record_layout_1( double => "value", size_t => "index" );
    }
    {

        package Math::RiceMath::Verify::FFI::AbsMaximum32;
        FFI::Platypus::Record::record_layout_1( float => "value", size_t => "index" );
    }
    {

        package Math::RiceMath::Verify::FFI::DistanceMaximum;
        FFI::Platypus::Record::record_layout_1( uint64 => "value", size_t => "index" );
    }
    {

        package Math::RiceMath::Verify::FFI::Table;
        FFI::Platypus::Record::record_layout_1(
            size_t => "columns",
            size_t => "header",
            size_t => "records"
        );
    }
    {

        package Math::RiceMath::Verify::FFI::Score;
        FFI::Platypus::Record::record_layout_1(
            Math::RiceMath::Verify::FFI::score_layout('double') );
    }
    {

        package Math::RiceMath::Verify::FFI::Score32;
        FFI::Platypus::Record::record_layout_1(
            Math::RiceMath::Verify::FFI::score_layout('float') );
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

=cut
