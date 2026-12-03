package Math::RiceMath::Verify;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use Encode qw(encode);
use Exporter qw(import);
use FFI::Platypus::Buffer qw(scalar_to_buffer);

use Math::RiceMath::Verify::Error ();
use Math::RiceMath::Verify::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per C function: name, C name, argument names, argument kinds, output kind, precisions.
# Argument kinds: T (the precision), D (always double), text, Tarr, Darr. Output kinds:
# T, D, int32, distance, ulpmax.
my @BOTH = ( [ q{}, 'double' ], [ '_f32', 'float' ] );
my @F64  = ( [ q{}, 'double' ] );
my @F32  = ( [ q{}, 'float' ] );
my @TABLE = (
    [ 'class',             'class',             [qw(x)],               [qw(T)],      'int32',    \@BOTH ],
    [ 'class_match',       'class_match',       [qw(expected got)],    [qw(T T)],    'int32',    \@BOTH ],
    [ 'abs_error',         'abs_error',         [qw(expected got)],    [qw(T T)],    'T',        \@BOTH ],
    [ 'rel_error',         'rel_error',         [qw(expected got)],    [qw(T T)],    'T',        \@BOTH ],
    [ 'ulp_distance',      'ulp_distance',      [qw(a b)],             [qw(T T)],    'distance', \@BOTH ],
    [ 'ulp_size',          'ulp_size',          [qw(x)],               [qw(T)],      'T',        \@BOTH ],
    [ 'parse_f64',         'parse_f64',         [qw(text)],            [qw(text)],   'T',        \@F64 ],
    [ 'parse_f32',         'parse_f32',         [qw(text)],            [qw(text)],   'T',        \@F32 ],
    [ 'ulp_error',         'ulp_error',         [qw(oracle got)],      [qw(D T)],    'D',        \@BOTH ],
    [ 'signed_ulp_error',  'signed_ulp_error',  [qw(oracle got)],      [qw(D T)],    'D',        \@BOTH ],
    [ 'max_ulp_error',     'max_ulp_error',     [qw(oracle got)],      [qw(Darr Tarr)], 'ulpmax', \@BOTH ],
);

my %OUT = (
    int32    => [ ['int32*'],            sub { [ \( my $v = 0 ) ] },     sub { ${ $_[0][0] } } ],
    T        => [ ['T*'],                sub { [ \( my $v = 0 ) ] },     sub { ${ $_[0][0] } } ],
    D        => [ ['double*'],           sub { [ \( my $v = 0 ) ] },     sub { ${ $_[0][0] } } ],
    distance => [
        [ 'uint64*', 'int32*' ],
        sub { [ \( my $v = 0 ), \( my $p = 0 ) ] },
        sub { ${ $_[0][1] } ? ${ $_[0][0] } : undef },
    ],
    ulpmax => [
        ['ulp_maximum_t'],
        sub { [ Math::RiceMath::Verify::FFI::UlpMaximum->new ] },
        sub { { value => $_[0][0]->value, index => $_[0][0]->index } },
    ],
);

sub _lower {
    my ( $kind, $precision, $value, $keep ) = @_;
    return $value if $kind eq 'T' || $kind eq 'D';
    my @items = $kind eq 'text' ? ( encode( 'UTF-8', $value ) ) : ();
    if ( $kind ne 'text' ) {
        my $template = $kind eq 'Tarr' && $precision eq 'float' ? 'f*' : 'd*';
        @items = ( pack $template, @{$value} );
    }
    push @{$keep}, $items[0];
    my ( $pointer, $size ) = scalar_to_buffer( $items[0] );
    my $count = $kind eq 'text' ? $size : scalar @{$value};
    return ( $pointer, $count );
}

sub _ctypes {
    my ( $types, $out, $precision ) = @_;
    my @c = map { $_ =~ /\A(?:text|[TD]arr)\z/msx ? ( 'opaque', 'size_t' ) : ( $_ eq 'T' ? $precision : 'double' ) } @{$types};
    push @c, map { my $t = $_; $t =~ s/\AT/$precision/msx; $t } @{ $OUT{$out}[0] };
    return [ @c, 'detail_t' ];
}

sub _make_sub {
    my ( $name, $cname, $args, $types, $out, $precision ) = @_;
    my $function;
    return sub {
        croak "$name expects " . scalar @{$args} . ' arguments' if @_ != @{$args};
        $function //= Math::RiceMath::Verify::FFI::platypus()
            ->function( "rm_verify_$cname" => _ctypes( $types, $out, $precision ), 'int32' );
        my @keep;
        my @values = map { _lower( $types->[$_], $precision, $_[$_], \@keep ) } 0 .. $#_;
        my $state  = $OUT{$out}[1]->();
        my $detail = Math::RiceMath::Verify::FFI::Detail->new;
        my $code   = $function->call( @values, @{$state}, $detail );
        if ($code) {
            $detail->code($code) if !$detail->code;
            Math::RiceMath::Verify::Error->from_detail($detail);
        }
        return $OUT{$out}[2]->($state);
    };
}

for my $row (@TABLE) {
    my ( $name, $cname, $args, $types, $out, $precisions ) = @{$row};
    for my $pair ( @{$precisions} ) {
        my ( $suffix, $precision ) = @{$pair};
        my $public = $name . $suffix;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the loop installs one public sub per table line
        no strict 'refs';
        *{$public} = _make_sub( $public, $cname . $suffix, $args, $types, $out, $precision );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Verify - Perl bindings for the RiceMath verification C library

=head1 DESCRIPTION

Calls the C library through FFI::Platypus. Each function is one table line; an
C<_f32> twin uses single precision. C<max_ulp_error> returns a hash ref with
C<value> and C<index>; C<ulp_distance> returns undef when undefined.

=head1 FUNCTIONS

=over 4

=item class(x), class_f32(x)

=item class_match(expected, got), class_match_f32(expected, got)

=item abs_error(expected, got), abs_error_f32(expected, got)

=item rel_error(expected, got), rel_error_f32(expected, got)

=item ulp_distance(a, b), ulp_distance_f32(a, b)

=item ulp_size(x), ulp_size_f32(x)

=item parse_f64(text)

=item parse_f32(text)

=item ulp_error(oracle, got), ulp_error_f32(oracle, got)

=item signed_ulp_error(oracle, got), signed_ulp_error_f32(oracle, got)

=item max_ulp_error(oracle, got), max_ulp_error_f32(oracle, got)

Each is the C function of the same name; see the C API document.

=back

=head1 NOT YET BOUND

Not exported by the C library yet, so not bound: C<parse_expect>, C<list>,
C<write_repr_f64>, C<write_repr_f32>, C<x_bin>, C<error_bin>,
C<merge_histograms>, C<histogram_total>, C<error_quantile>.

=head1 ERRORS

A non-zero code throws a subclass of L<Math::RiceMath::Verify::Error> with the
fields of the C detail; a missing library throws its C<LibraryNotFound>.

=cut
