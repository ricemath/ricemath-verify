package main;

use 5.020;
use strict;
use warnings;

use Carp    qw(croak);
use English qw(-no_match_vars $INPUT_RECORD_SEPARATOR);
use Math::RiceMath::Verify ();
require Test2::V0;
Test2::V0->import;

# The expected numbers below are exact IEEE 754 facts (powers of two) and the results
# printed in docs/c-api.md for the C example; they were not typed from a fixture file.
# The Rust core was not run for this file; the C library returns the Rust bits.
my $eps64 = 2**-52;
my $eps32 = 2**-23;

sub same_bits {
    my ( $got, $want, $template, $name ) = @_;
    return is( unpack( q{H*}, pack $template, $got ), unpack( q{H*}, pack $template, $want ), $name );
}

sub call {
    my ( $name, @args ) = @_;
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- looks up a public sub by name
    return &{ 'Math::RiceMath::Verify::' . $name }(@args);
}

# Given the C library, when each metric function runs, then it returns the core bits.
my $inf = 9**9**9;
for my $suffix ( q{}, q{_f32} ) {
    my $t = $suffix ? q{f} : q{d};
    same_bits( call( "abs_error$suffix", 1, 1.25 ), 0.25, $t, "abs_error$suffix 1 1.25" );
    same_bits( call( "abs_error$suffix", 2, 1 ),    1,    $t, "abs_error$suffix 2 1" );
    same_bits( call( "rel_error$suffix", 1, 1.25 ), 0.25, $t, "rel_error$suffix 1 1.25" );
    same_bits( call( "rel_error$suffix", 1, 1 ),    0,    $t, "rel_error$suffix 1 1" );
    is( call( "class_match$suffix", 1, 1 ),    1, "class_match$suffix 1 1" );
    is( call( "class_match$suffix", 1, $inf ), 0, "class_match$suffix 1 inf" );
    is( call( "class$suffix", 1 ), call( "class$suffix", 2 ), "class$suffix of normal numbers agrees" );
    isnt( call( "class$suffix", 1 ), call( "class$suffix", $inf ), "class$suffix of inf differs" );
}

# Given two numbers, when the ULP functions run, then they return the core values.
is( call( 'ulp_distance', 1, 1 ),         0, q{ulp_distance 1 1} );
is( call( 'ulp_distance', 1, 1 + $eps64 ), 1, q{ulp_distance 1 1+eps} );
is( call( 'ulp_distance_f32', 1, 1 ),         0, q{ulp_distance_f32 1 1} );
is( call( 'ulp_distance_f32', 1, 1 + $eps32 ), 1, q{ulp_distance_f32 1 1+eps} );
same_bits( call( 'ulp_size',     1 ), $eps64,     q{d}, q{ulp_size 1} );
same_bits( call( 'ulp_size',     2 ), 2 * $eps64, q{d}, q{ulp_size 2} );
same_bits( call( 'ulp_size_f32', 1 ), $eps32,     q{f}, q{ulp_size_f32 1} );
same_bits( call( 'ulp_size_f32', 2 ), 2 * $eps32, q{f}, q{ulp_size_f32 2} );

# Given text, when the parsers run, then they return the number.
same_bits( call( 'parse_f64', q{2.5} ),    2.5,    q{d}, q{parse_f64 2.5} );
same_bits( call( 'parse_f64', q{-0.125} ), -0.125, q{d}, q{parse_f64 -0.125} );
same_bits( call( 'parse_f32', q{2.5} ),    2.5,    q{f}, q{parse_f32 2.5} );
same_bits( call( 'parse_f32', q{-0.125} ), -0.125, q{f}, q{parse_f32 -0.125} );

# Given an oracle and a result, when the fractional functions run, then they return the core values.
for my $suffix ( q{}, q{_f32} ) {
    my $eps = $suffix ? $eps32 : $eps64;
    same_bits( call( "ulp_error$suffix", 1, 1 ), 0, q{d}, "ulp_error$suffix 1 1" );
    same_bits( call( "ulp_error$suffix", 1, 1 + $eps ), 1, q{d}, "ulp_error$suffix 1 1+eps" );
    same_bits( call( "signed_ulp_error$suffix", 1, 1 ), 0, q{d}, "signed_ulp_error$suffix 1 1" );
    is( abs( call( "signed_ulp_error$suffix", 1, 1 + $eps ) ),
        1, "signed_ulp_error$suffix has magnitude 1" );
    is( call( "max_ulp_error$suffix", [ 1, 2 ], [ 1, 2 ] ),
        { value => 0, index => 0 }, "max_ulp_error$suffix of equal arrays" );
    is( call( "max_ulp_error$suffix", [ 1, 1 ], [ 1, 1 + $eps ] ),
        { value => 1, index => 1 }, "max_ulp_error$suffix finds the first maximum" );
}

# Given invalid input, when a function runs, then it throws the class with the C detail.
my $failure = dies { Math::RiceMath::Verify::parse_f64(q{2.5x}) };
isa_ok( $failure, ['Math::RiceMath::Verify::Error::InvalidInput'], q{parse error class} );
isa_ok( $failure, ['Math::RiceMath::Verify::Error'],               q{base class} );
is(
    [ map { $failure->$_ } qw(status kind kind_name position field reason expected) ],
    [ 257, 1, q{invalid_input}, 1, q{text}, q{invalid f64 text}, undef ],
    q{fields of the C detail}
);
like( "$failure", qr/invalid[ ]f64[ ]text/msx, q{stringifies to the message} );

$failure = dies { Math::RiceMath::Verify::max_ulp_error( [1], [ 1, 2 ] ) };
isa_ok( $failure, ['Math::RiceMath::Verify::Error::InvalidInput'], q{length mismatch class} );
$failure = dies { Math::RiceMath::Verify::Error::LibraryNotFound->throw( reason => q{missing} ) };
isa_ok( $failure, ['Math::RiceMath::Verify::Error::LibraryNotFound'], q{library class} );

# Given the module source, when its POD is read, then every export has an entry.
my $source = $INC{'Math/RiceMath/Verify.pm'};
open my $input, q{<}, $source or croak "Cannot open $source: $!";
my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$input> };
close $input or croak "Cannot close $source: $!";
my @exports = @Math::RiceMath::Verify::EXPORT_OK;
is( scalar @exports, 20, q{twenty names are exported} );
for my $name (@exports) {
    like( $text, qr/^=item[ ].*\b\Q$name\E\(/msx, "POD for $name" );
}
like( $text, qr/^=head1[ ]ERRORS/msx, q{POD has ERRORS} );

done_testing();

1;
