package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin;
use Math::RiceMath::Verify qw(merge_histograms histogram_total error_quantile
    merge_histograms_f32 histogram_total_f32 error_quantile_f32);
use Test2::V0;

# Given tests/data/histogram_merge.tsv, when each row runs in f64 and f32, then the result
# equals the value column, or the error names the argument of the error column.
my $data = File::Spec->catfile( $FindBin::Bin, qw(.. .. tests data histogram_merge.tsv) );
skip_all('the reference data is in the repository only') if !-f $data;
open my $in, '<', $data or croak "cannot open $data";
chomp( my @raw = <$in> );
my @lines = grep { !/\A(?:\#|function\t)/msx } @raw;
close $in or croak 'cannot close';

sub one_case {
    my ($pair) = @_;
    my ( $x, $d ) = split /:/msx, $pair;
    return { x => $x eq 'nan' ? 'nan' + 0 : $x + 0, ulps => $d eq 'none' ? undef : $d + 0 };
}

sub cases {
    my ($text) = @_;
    return [] if $text eq q{-};
    return [ map { one_case($_) } split /,/msx, $text ];
}
my ( $rows, $errors ) = ( 0, 0 );
for my $line (@lines) {
    my ( $name, undef, $args, $error, $value ) = split /\t/msx, $line;
    my ( $a, $b ) = split /[|]/msx, $args, 2;
    $b //= q{};
    my $axis = { kind => 0, lo => 0, hi => 4 };
    my $code = {
        merge_histograms => sub {
            my ( $f, $ax ) = @_;
            my $from = { kind => 0, lo => 0, hi => $error eq q{-} ? 4 : 8 };
            return join q{,}, @{ $f->( $ax, cases($a), $from, cases($b) ) };
        },
        histogram_total => sub { my ( $f, $ax ) = @_; return $f->( $ax, cases($a) ) },
        error_quantile  => sub {
            my ( $f, $ax ) = @_;
            my ( $n, $d ) = split m{/}msx, $b;
            return $f->( $ax, cases($a), $n + 0, $d + 0 ) // 'none';
        },
    }->{$name};
    for my $suffix ( q{}, '_f32' ) {
        my $f = \&{ 'Math::RiceMath::Verify::' . $name . $suffix };
        if ( $error eq q{-} ) {
            is( $code->( $f, $axis ), $value, "$name$suffix $args" );
        }
        else {
            my ( $kind, $field ) = split /:/msx, $error;
            my $e = dies { $code->( $f, $axis ) };
            isa_ok( $e, ['Math::RiceMath::Verify::Error'], "$name$suffix $args" );
            is( [ $e->kind_name, $e->field =~ s/\0.*//msxr ], [ 'invalid_input', $field ], $error );
            $errors++ if $suffix eq q{};
        }
    }
    $rows++;
}
is( $rows,   38, 'rows' );
is( $errors, 4,  'error rows' );

# Given an unequal axis, when merge_histograms runs, then it throws InvalidInput.
like(
    dies {
        merge_histograms( { kind => 0, lo => 0, hi => 4 }, [], { kind => 0, lo => 0, hi => 8 }, [] )
    },
    qr/from/msx,
    'unequal axes'
);
done_testing();
1;
