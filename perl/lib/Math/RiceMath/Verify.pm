package Math::RiceMath::Verify;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Encode                        qw(encode);
use FFI::Platypus::Buffer         qw(scalar_to_buffer buffer_to_scalar);
use Exporter                      qw(import);
use Math::RiceMath::Verify::Error ();
use Math::RiceMath::Verify::FFI   ();
our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();

sub platform_libraries {
    my ($os) = @_;
    return qw(ricemath_verify_capi.dll libricemath_verify_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_verify_capi.dylib')                        if $os eq 'darwin';
    return ('libricemath_verify_capi.so');
}

sub _alien_libraries {
    my @paths;
    eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs; 1 } or return ();
    return @paths;
}

sub _check_libraries {
    my @paths;
    eval {
        require FFI::CheckLib;
        @paths = FFI::CheckLib::find_lib( lib => 'ricemath_verify_capi' );
        1;
    } or return ();
    return @paths;
}

sub _system_dirs {
    my ($os)      = @_;
    my @vars      = $os eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator = $os eq 'MSWin32' ? qr/;/msx : qr/:/msx;
    return (
        (   map {
                grep {length} split $separator, $ENV{$_} // q{}
            } @vars
        ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
}

sub _missing_library {
    my ( $os, $env ) = @_;
    my $names = join ', ', platform_libraries($os);
    my $named = defined $env && length $env ? $env : '(unset)';
    return Math::RiceMath::Verify::Error::LibraryNotFound->throw(
        reason => "library not found: RICEMATH_VERIFY_LIB=$named; expected $names; "
            . 'https://github.com/ricemath/ricemath-verify/releases',
        field => 'RICEMATH_VERIFY_LIB',
    );
}

# Optional arguments isolate filesystem roots for discovery tests.
sub library_path {
    my (%paths) = @_;
    my $os      = $paths{os} // $^O;
    my $env     = $ENV{RICEMATH_VERIFY_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        return _missing_library( $os, $env );
    }
    for my $file ( _alien_libraries() ) {
        return $file if defined $file && -f $file;
    }
    my @names = platform_libraries($os);
    my $inc   = $paths{inc} // \@INC;
    for my $dir ( @{$inc} ) {
        next if ref $dir;
        for my $name (@names) {
            my $file = File::Spec->catfile( $dir, 'auto', 'share', 'dist',
                'Math-RiceMath-Verify', $name );
            return $file if -f $file;
        }
    }
    for my $file ( _check_libraries() ) {
        return $file if defined $file && -f $file;
    }
    my $dirs = $paths{dirs} // [ _system_dirs($os) ];
    my $root = $paths{root}
        // File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), (q{..}) x 4 );
    for my $dir ( @{$dirs}, File::Spec->catdir( $root, 'target', 'release' ) ) {
        for my $name (@names) {
            my $file = File::Spec->catfile( $dir, $name );
            return $file if -f $file;
        }
    }
    return _missing_library( $os, $env );
}

my @BOTH  = ( [ q{}, 'double' ], [ '_f32', 'float' ] );
my @F64   = ( [ q{}, 'double' ] );
my @F32   = ( [ q{}, 'float' ] );
my @TABLE = (
    [ 'class',            'class',            [qw(x)],            [qw(T)],    'sint32',    \@BOTH ],
    [ 'class_match',      'class_match',      [qw(expected got)], [qw(T T)],  'sint32',    \@BOTH ],
    [ 'abs_error',        'abs_error',        [qw(expected got)], [qw(T T)],  'T',         \@BOTH ],
    [ 'rel_error',        'rel_error',        [qw(expected got)], [qw(T T)],  'T',         \@BOTH ],
    [ 'ulp_distance',     'ulp_distance',     [qw(a b)],          [qw(T T)],  'distance',  \@BOTH ],
    [ 'ulp_size',         'ulp_size',         [qw(x)],            [qw(T)],    'T',         \@BOTH ],
    [ 'parse_f64',        'parse_f64',        [qw(text)],         [qw(text)], 'T',         \@F64 ],
    [ 'parse_f32',        'parse_f32',        [qw(text)],         [qw(text)], 'T',         \@F32 ],
    [ 'ulp_error',        'ulp_error',        [qw(oracle got)],   [qw(D T)],  'D',         \@BOTH ],
    [ 'signed_ulp_error', 'signed_ulp_error', [qw(oracle got)],   [qw(D T)],  'D',         \@BOTH ],
    [ 'max_ulp_error',    'max_ulp_error',    [qw(oracle got)], [qw(Darr Tarr)], 'ulpmax', \@BOTH ],
    [ 'parse_table',      'parse_table',      [qw(text)],       [qw(text)],      'table',  \@BOTH ],
    [ 'read_file',        'read_file',        [qw(path)],       [qw(text)],      'bytes',  \@BOTH ],
    [ 'check', 'check', [qw(tolerance expected got)], [qw(tolerance T T)],       'sint32', \@BOTH ],
    [ 'first_passing', 'first_passing', [qw(tiers expected got)], [qw(tiers T T)], 'tier', \@BOTH ],
    [ 'min_abs',       'min_abs',       [qw(expected got)],       [qw(T T)],       'T',    \@BOTH ],
    [ 'min_rel',       'min_rel',       [qw(expected got)],       [qw(T T)],       'T',    \@BOTH ],
    [ 'growth_fit',    'growth_fit',    [qw(sizes errors)], [qw(Tarr Tarr)],    'growth',  \@BOTH ],
    [ 'write_summary', 'write_summary', [qw(w score)],      [qw(writer score)], 'count',   \@BOTH ],
    [   'write_markdown',    'write_markdown',
        [qw(w title score)], [qw(writer text score)],
        'count',             \@BOTH
    ],
    [ 'l2_norm',       'l2_norm',       [qw(x)],            [qw(Tarr)],      'T',      \@BOTH ],
    [ 'rel_l2_error',  'rel_l2_error',  [qw(expected got)], [qw(Tarr Tarr)], 'T',      \@BOTH ],
    [ 'rel_max_error', 'rel_max_error', [qw(expected got)], [qw(Tarr Tarr)], 'T',      \@BOTH ],
    [ 'max_abs_error', 'max_abs_error', [qw(expected got)], [qw(Tarr Tarr)], 'absmax', \@BOTH ],
    [ 'l1_norm',       'l1_norm',       [qw(x)],            [qw(Tarr)],      'T',      \@BOTH ],
    [ 'rel_l1_error',  'rel_l1_error',  [qw(expected got)], [qw(Tarr Tarr)], 'T',      \@BOTH ],
    [   'max_ulp_distance', 'max_ulp_distance', [qw(expected got)], [qw(Tarr Tarr)],
        'distmax',          \@BOTH
    ],
);
my %OUT = (
    sint32   => [ ['sint32*'], sub { [ \( my $v = 0 ) ] }, sub { ${ $_[0][0] } } ],
    T        => [ ['T*'],      sub { [ \( my $v = 0 ) ] }, sub { ${ $_[0][0] } } ],
    D        => [ ['double*'], sub { [ \( my $v = 0 ) ] }, sub { ${ $_[0][0] } } ],
    distance => [
        [ 'uint64*', 'sint32*' ],
        sub { [ \( my $v = 0 ), \( my $p = 0 ) ] },
        sub { ${ $_[0][1] } ? ${ $_[0][0] } : undef },
    ],
    ulpmax => [
        ['ulp_maximum_t'],
        sub { [ Math::RiceMath::Verify::FFI::UlpMaximum->new ] },
        sub { { value => $_[0][0]->value, index => $_[0][0]->index } },
    ],
);
$OUT{count} = [ ['size_t*'], sub { [ \( my $v = 0 ) ] }, sub { ${ $_[0][0] } } ];

for my $precision (qw(double float)) {
    for my $row (
        [ table   => 'Table',           [qw(columns header records)] ],
        [ tier    => 'Tier',            [qw(value present)] ],
        [ growth  => 'Growth',          [qw(exponent intercept)] ],
        [ absmax  => 'AbsMaximum',      [qw(value index)] ],
        [ distmax => 'DistanceMaximum', [qw(value index)] ]
        )
    {
        my ( $key, $class, $fields ) = @{$row};
        $class .= '32' if $precision eq 'float' && ( $key eq 'growth' || $key eq 'absmax' );
        $class = 'Math::RiceMath::Verify::FFI::' . $class;
        $OUT{"${key}_$precision"} = [
            ['opaque'],
            sub { [ $class->new ] },
            sub {
                my $v = $_[0][0];
                return $v->present ? $v->value : undef if $key eq 'tier';
                return { map { $_ => $v->$_ } @{$fields} };
            }
        ];
    }
}

sub _record {
    my ( $name, $precision, $values ) = @_;
    my $class = 'Math::RiceMath::Verify::FFI::' . $name . ( $precision eq 'float' ? '32' : q{} );
    return $class->new( %{$values} );
}

sub _buffer {
    my ( $buffer, $keep ) = @_;
    require FFI::Platypus::Buffer;
    push @{$keep}, length($buffer) ? $buffer : "\0";
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( $keep->[-1] );
    return $pointer;
}

sub _score {
    my ( $precision, $score, $keep ) = @_;
    croak 'score needs exactly three tiers' if @{ $score->{tiers} } != 3;
    my %values = map { $_ => $score->{$_} } qw(axis lo hi);
    for my $i ( 0 .. 2 ) {
        for my $field (qw(kind abs rel ulps)) {
            $values{"$field$i"} = $score->{tiers}[$i]{$field} // 0;
        }
    }
    my $cases = join q{}, map { ${ _record( 'Case', $precision, $_ ) } } @{ $score->{cases} };
    $values{cases} = _buffer( $cases, $keep );
    $values{len}   = scalar @{ $score->{cases} };
    return _record( 'Score', $precision, \%values );
}

sub _lower {
    my ( $kind, $precision, $value, $keep ) = @_;
    return $value if $kind eq 'T' || $kind eq 'D';
    return _buffer( ${ _score( $precision, $value, $keep ) }, $keep ) if $kind eq 'score';
    if ( $kind eq 'tolerance' || $kind eq 'tiers' ) {
        my @tiers = $kind eq 'tiers' ? @{$value} : ($value);
        my $bytes = join q{}, map {
            ${  _record(
                    'Tolerance',
                    $precision,
                    {   kind => $_->{kind} // 0,
                        abs  => $_->{abs}  // 0,
                        rel  => $_->{rel}  // 0,
                        ulps => $_->{ulps} // 0
                    }
                )
            }
        } @tiers;
        my $pointer = _buffer( $bytes, $keep );
        return $kind eq 'tiers' ? ( $pointer, scalar @tiers ) : $pointer;
    }
    if ( $kind eq 'writer' ) {
        my $callback = Math::RiceMath::Verify::FFI::platypus()->closure(
            sub {
                my ( $ctx, $data, $len ) = @_;
                my $ok
                    = eval { $value->( FFI::Platypus::Buffer::buffer_to_scalar( $data, $len ) ); 1 };
                return $ok ? 0 : 1;
            }
        );
        push @{$keep}, $callback;
        return ( $callback, undef );
    }
    my $text = $kind eq 'text';
    my $buffer
        = $text
        ? encode( 'UTF-8', $value )
        : pack( $kind eq 'Tarr' && $precision eq 'float' ? 'f*' : 'd*', @{$value} );
    return ( _buffer( $buffer, $keep ), $text ? length($buffer) : scalar @{$value} );
}

sub _ctypes {
    my ( $types, $out, $precision ) = @_;
    my @c = map {
              $_ eq 'writer'                        ? ( '(opaque,opaque,size_t)->sint32', 'opaque' )
            : $_ eq 'tolerance' || $_ eq 'score'    ? ('opaque')
            : $_ =~ /\A(?:text|tiers|[TD]arr)\z/msx ? ( 'opaque', 'size_t' )
            : ( $_ eq 'T' ? $precision : 'double' )
    } @{$types};
    for my $type ( @{ $OUT{$out}[0] } ) {
        my $resolved = $type;
        $resolved =~ s/\AT/$precision/msx;
        push @c, $resolved;
    }
    return [ @c, 'detail_t' ];
}

sub _make_sub {
    my ( $row, $precision ) = @_;
    my ( $name, $cname, $args, $types, $out ) = @{$row};
    return _file_sub($cname) if $out eq 'bytes';
    $out .= "_$precision"    if $out =~ /\A(?:table|tier|growth|absmax|distmax)\z/msx;
    my $function;
    return sub {
        croak "$name expects " . scalar @{$args} . ' arguments' if @_ != @{$args};
        $function //= Math::RiceMath::Verify::FFI::platypus()
            ->function( "rm_verify_$cname" => _ctypes( $types, $out, $precision ), 'sint32' );
        my @keep;
        my @values  = map { _lower( $types->[$_], $precision, $_[$_], \@keep ) } 0 .. $#_;
        my $state   = $OUT{$out}[1]->();
        my $detail  = Math::RiceMath::Verify::FFI::Detail->new;
        my @outputs = map {
            $OUT{$out}[0][0] eq 'opaque'
                ? ( FFI::Platypus::Buffer::scalar_to_buffer( ${$_} ) )[0]
                : $_
        } @{$state};
        my $code = $function->call( @values, @outputs, $detail );
        if ($code) {
            $detail->code($code) if !$detail->code;
            Math::RiceMath::Verify::Error->from_detail($detail);
        }
        return $OUT{$out}[2]->($state);
    };
}

sub _file_sub {
    my ($cname) = @_;
    my $function;
    return sub {
        croak 'read_file expects one path' if @_ != 1;
        $function //= Math::RiceMath::Verify::FFI::platypus()->function(
            "rm_verify_$cname" => [ 'opaque', 'size_t', 'opaque', 'size_t', 'size_t*', 'detail_t' ],
            'sint32'
        );
        my @keep;
        my @path     = _lower( 'text', 'double', $_[0], \@keep );
        my $capacity = 4096;
        while (1) {
            my $buffer    = "\0" x $capacity;
            my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer($buffer);
            my $out       = 0;
            my $detail    = Math::RiceMath::Verify::FFI::Detail->new;
            my $code      = $function->call( @path, $pointer, $capacity, \$out, $detail );
            return substr( $buffer, 0, $out ) if !$code;
            Math::RiceMath::Verify::Error->from_detail($detail)
                if $detail->field !~ /\Acapacity(?:\x00|\z)/msx;
            $capacity *= 2;
        }
    };
}

for my $row (@TABLE) {
    my ( $name, $cname, $args, $types, $out, $precisions ) = @{$row};
    for my $pair ( @{$precisions} ) {
        my ( $suffix, $precision ) = @{$pair};
        my $public = $name . $suffix;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the loop installs one public sub per table line
        no strict 'refs';
        *{$public} = _make_sub( [ $public, $cname . $suffix, $args, $types, $out ], $precision );
        push @EXPORT_OK, $public;
    }
}
1;
__END__

=head1 NAME

Math::RiceMath::Verify - Measure numerical errors and check tolerance limits

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Verify qw(abs_error ulp_distance l2_norm);
    printf "absolute error = %g\n", abs_error(1, 1.25);
    printf "ULP distance = %d\n", ulp_distance(1, 1);
    printf "vector length = %g\n", l2_norm([3, 4]);

This prints:

    absolute error = 0.25
    ULP distance = 0
    vector length = 5

=head1 DESCRIPTION

This module measures the error of numerical results. It compares floats,
checks tolerance limits, measures vector errors, reads tables, and writes
scores. It calls the Rust core through the C shared library
C<ricemath-verify-capi> with L<FFI::Platypus>. It adds no formulas of its own.

Get a prebuilt library from
L<https://github.com/ricemath/ricemath-verify/releases>.
Set C<RICEMATH_VERIFY_LIB> to its path if needed.

=head1 INSTALLATION

Use Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.
Install the prebuilt C<ricemath-verify-capi> shared library from
L<https://github.com/ricemath/ricemath-verify/releases>.
Set C<RICEMATH_VERIFY_LIB> to the library path, or put it in a system library
folder. Then install the Perl module:

    cpanm Math::RiceMath::Verify

To build the C library from a source checkout, run this from the repository root:

    cargo build --offline --locked -j 2 --release -p ricemath-verify-capi

The module also searches Alien::RiceMath, distribution share directories,
FFI::CheckLib, system library directories, and the checkout's C<target/release>.
An explicit C<RICEMATH_VERIFY_LIB> takes priority. A missing explicit file
throws C<LibraryNotFound>.

=head1 EXPORTS

Nothing is exported by default. Select names from C<@EXPORT_OK>:

    use Math::RiceMath::Verify qw(abs_error rel_error_f32);

Each function below is in C<@EXPORT_OK>. The C<_f32> forms use binary32.
C<parse_f64> and C<parse_f32> select their type by name.

=head1 FUNCTIONS

Calls use Perl numbers, strings, array refs, hash refs, and code refs.
See L</NUMBER TYPES AND ACCURACY> for their layouts.
Error names below are subclasses of C<Math::RiceMath::Verify::Error>.
All native calls can throw the library errors in L</ERRORS>.
A wrong argument count throws a plain C<croak> message.

=head2 class

Tells you what kind of number a float is.

    class($x)

Inputs: C<x> (number): the float to classify; any value. Return: integer code from 0 (NaN) to 8
(positive infinity), in the same order as the Go C<Class> values. Errors: None. This function
gives no error.

    use Math::RiceMath::Verify qw(class);
    my $c = class(0.0);
    print "class = $c\n";

=head2 class_f32

C<class_f32($x)> is the binary32 form of L</class>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $c = class_f32(0.0);
    print "class_f32 = $c\n";

=head2 class_match

Tells you if the got value is the right kind of number.

    class_match($expected, $got)

Inputs: C<expected> (number): the right value; any value. C<got> (number): the value to check;
any value. Return: integer: 1 when the classes match, else 0. Errors: None. This function gives
no error.

    use Math::RiceMath::Verify qw(class_match);
    printf "match = %s\n", class_match( 1.0, 2.5 ) ? 'true' : 'false';

=head2 class_match_f32

C<class_match_f32($expected, $got)> is the binary32 form of L</class_match>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "match = %s\n", class_match_f32( 1.0, 2.5 ) ? 'true' : 'false';

=head2 abs_error

Tells you how far the got value is from the expected value.

    abs_error($expected, $got)

Inputs: C<expected> (number): the right value; finite. C<got> (number): the value to check;
finite. Return: number, in input units: C<|got - expected|>. Errors: C<InvalidInput>, C<field> =
C<expected or got>: The value is NaN or infinite. Give a finite value. C<NoValue>: The error is
larger than the largest finite float. Use smaller values.

    use Math::RiceMath::Verify qw(abs_error);
    printf "abs_error = %.10g\n", abs_error( 1.0, 1.25 );

=head2 abs_error_f32

C<abs_error_f32($expected, $got)> is the binary32 form of L</abs_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "abs_error_f32 = %.10g\n", abs_error_f32( 1.0, 1.25 );

=head2 rel_error

Tells you the error as a share of the expected value.

    rel_error($expected, $got)

Inputs: C<expected> (number): the right value; finite, not 0. C<got> (number): the value to
check; finite. Return: number, no unit: C<|got - expected| / |expected|>. Errors:
C<InvalidInput>, C<field> = C<expected or got>: The value is NaN or infinite, or C<expected> is
0. Give finite values, and a non-zero C<expected>. C<NoValue>: The result is too large for the
type. Use smaller differences.

    use Math::RiceMath::Verify qw(rel_error);
    printf "rel_error = %.10g\n", rel_error( 2.0, 2.5 );

=head2 rel_error_f32

C<rel_error_f32($expected, $got)> is the binary32 form of L</rel_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "rel_error_f32 = %.10g\n", rel_error_f32( 2.0, 2.5 );

=head2 ulp_distance

Tells you how many steps lie between two floats.

    ulp_distance($a, $b)

Inputs: C<a> (number): the first float; any value. C<b> (number): the second float; any value.
Return: integer in ULP steps, or C<undef> in the cases where Go gives C<false>. Errors: None.
This function gives no error.

    use Math::RiceMath::Verify qw(ulp_distance);
    my $distance = ulp_distance( 1.0, 1.0000000000000002 );
    printf "distance = %d, defined = %s\n", $distance, defined $distance ? 'true' : 'false';

=head2 ulp_distance_f32

C<ulp_distance_f32($a, $b)> is the binary32 form of L</ulp_distance>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $distance = ulp_distance_f32( 1.0, 1.0000000000000002 );
    printf "distance = %d, defined = %s\n", $distance, defined $distance ? 'true' : 'false';

=head2 ulp_size

Tells you the size of one step at a number.

    ulp_size($x)

Inputs: C<x> (number): the float to measure at; finite; the sign does not matter. Return:
number, in input units: the same distance. Errors: C<InvalidInput>, C<field> = C<x>: C<x> is NaN
or infinite. Give a finite value.

    use Math::RiceMath::Verify qw(ulp_size);
    printf "ulp_size = %.10g\n", ulp_size(1.0);

=head2 ulp_size_f32

C<ulp_size_f32($x)> is the binary32 form of L</ulp_size>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "ulp_size_f32 = %.10g\n", ulp_size_f32(1.0);

=head2 ulp_error

Tells you the error of a result in steps, with a fraction.

    ulp_error($oracle, $got)

Inputs: C<oracle> (number): the exact answer; finite, not larger than the largest value of the
type of C<got>. C<got> (number): the result to check; finite. Return: number, in fractional
ULPs. Errors: C<InvalidInput>, C<field> = C<oracle>: C<oracle> is NaN, infinite or too large for
the type. Give a finite value in range. C<InvalidInput>, C<field> = C<got>: C<got> is NaN or
infinite. Give a finite value. C<NoValue>: The result is too large for C<float64>.

    use Math::RiceMath::Verify qw(ulp_error);
    printf "ulp_error = %.10g\n", ulp_error( 1.0, 1.0000000000000002 );

=head2 ulp_error_f32

C<ulp_error_f32($oracle, $got)> is the binary32 form of L</ulp_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "ulp_error_f32 = %.10g\n", ulp_error_f32( 1.0, 1.0000000000000002 );

=head2 signed_ulp_error

Tells you the error of a result in steps, with a fraction and a sign.

    signed_ulp_error($oracle, $got)

Inputs: C<oracle> (number): the exact answer; finite, not larger than the largest value of the
type of C<got>. C<got> (number): the result to check; finite. Return: number, in fractional
ULPs, with a sign. Errors: C<InvalidInput>, C<field> = C<oracle or got>: The value is NaN,
infinite or (for C<oracle>) too large for the type. Give a finite value in range. C<NoValue>:
The result is too large for C<float64>.

    use Math::RiceMath::Verify qw(signed_ulp_error);
    printf "signed_ulp_error = %.10g\n", signed_ulp_error( 1.0, 0.9999999999999999 );

=head2 signed_ulp_error_f32

C<signed_ulp_error_f32($oracle, $got)> is the binary32 form of L</signed_ulp_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "signed_ulp_error_f32 = %.10g\n", signed_ulp_error_f32( 1.0, 0.9999999999999999 );

=head2 max_ulp_error

Tells you the largest error of a list of results in steps, with a fraction, and where it is.

    max_ulp_error(\@oracle, \@got)

Inputs: C<oracle> (array ref): the exact answers; finite; same length as C<got>. C<got> (array
ref): the results to check; finite. Return: hash ref: C<value> (fractional ULPs) and C<index>
(zero-based). Errors: C<InvalidInput>, C<field> = C<oracle or got>: The lengths differ, or a
value is NaN, infinite or out of range. Give lists of the same length with finite values.

    use Math::RiceMath::Verify qw(max_ulp_error);
    my $r = max_ulp_error( [ 1, 2, 4 ], [ 1, 2.0000000000000004, 4 ] );
    printf "max_ulp_error = %.10g at %d\n", $r->{value}, $r->{index};

=head2 max_ulp_error_f32

C<max_ulp_error_f32(\@oracle, \@got)> is the binary32 form of L</max_ulp_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $r = max_ulp_error_f32( [ 1, 2, 4 ], [ 1, 2.0000000000000004, 4 ] );
    printf "max_ulp_error_f32 = %.10g at %d\n", $r->{value}, $r->{index};

=head2 check

Tells you if a result is close enough to the expected value.

    check($tolerance, $expected, $got)

Inputs: C<tolerance> (hash ref): the accepted error; from C<NewAbsRel> or C<NewUlps>; in Perl a
hash ref with C<kind>, C<abs>, C<rel>, C<ulps>. C<expected> (number): the right value; NaN and
infinity are allowed. C<got> (number): the value to check; NaN and infinity are allowed. Return:
integer: 1 when the case passes, else 0. Errors: C<InvalidInput>, C<field> = C<abs or rel>: The
tolerance has a limit that is NaN, infinite or below 0. Fix the tolerance. C<InvalidInput>,
C<field> = C<expected>: The tolerance has only a relative limit and C<expected> is 0. Add an
absolute limit.

    use Math::RiceMath::Verify qw(check);
    my $tolerance = { kind => 0, abs => 1e-9, rel => 1e-9 };
    printf "pass = %s\n", check( $tolerance, 1.0, 1.0000000001 ) ? 'true' : 'false';

=head2 check_f32

C<check_f32($tolerance, $expected, $got)> is the binary32 form of L</check>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $tolerance = { kind => 0, abs => 1e-9, rel => 1e-9 };
    printf "pass = %s\n", check_f32( $tolerance, 1.0, 1.0000000001 ) ? 'true' : 'false';

=head2 first_passing

Tells you the first tolerance in a list that accepts a result.

    first_passing(\@tiers, $expected, $got)

Inputs: C<tiers> (array ref): tolerances from strict to loose; not empty. C<expected> (number):
the right value; any value. C<got> (number): the value to check; any value. Return: tier index
(the first tier is 0), or C<undef> when no tier passes. Errors: C<InvalidInput>, C<field> =
C<tiers>: The list is empty. Give at least one tier. C<InvalidInput>, C<field> = C<abs, rel or
expected>: A tier fails in C<Check>. The first such error is returned at once. Fix that tier.

    use Math::RiceMath::Verify qw(first_passing);
    my @tiers = ( { kind => 1, ulps => 0 }, { kind => 1, ulps => 4 } );
    my $index = first_passing( \@tiers, 1.0, 1.0000000000000007 );
    printf "first passing tier = %d, found = %s\n", $index, defined $index ? 'true' : 'false';

=head2 first_passing_f32

C<first_passing_f32(\@tiers, $expected, $got)> is the binary32 form of L</first_passing>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my @tiers = ( { kind => 1, ulps => 0 }, { kind => 1, ulps => 4 } );
    my $index = first_passing_f32( \@tiers, 1.0, 1.0000000000000007 );
    printf "first passing tier = %d, found = %s\n", $index, defined $index ? 'true' : 'false';

=head2 min_abs

Tells you the smallest absolute limit that accepts a result. It is the same as the absolute
error.

    min_abs($expected, $got)

Inputs: C<expected> (number): the right value; finite. C<got> (number): the value to check;
finite. Return: number, in input units. Errors: C<InvalidInput>, C<field> = C<expected or got>:
The value is NaN or infinite. Give a finite value. C<NoValue>: The error is too large for the
type.

    use Math::RiceMath::Verify qw(min_abs);
    printf "min_abs = %.10g\n", min_abs( 1.0, 1.25 );

=head2 min_abs_f32

C<min_abs_f32($expected, $got)> is the binary32 form of L</min_abs>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "min_abs_f32 = %.10g\n", min_abs_f32( 1.0, 1.25 );

=head2 min_rel

Tells you the smallest relative limit that accepts a result. It is the same as the relative
error.

    min_rel($expected, $got)

Inputs: C<expected> (number): the right value; finite. C<got> (number): the value to check;
finite. Return: number, no unit. Errors: C<InvalidInput>, C<field> = C<expected or got>: A value
is NaN or infinite. Give a finite value. C<NoValue>: The result is too large for the type.

    use Math::RiceMath::Verify qw(min_rel);
    printf "min_rel = %.10g\n", min_rel( 2.0, 2.5 );

=head2 min_rel_f32

C<min_rel_f32($expected, $got)> is the binary32 form of L</min_rel>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "min_rel_f32 = %.10g\n", min_rel_f32( 2.0, 2.5 );

=head2 l2_norm

Tells you the length of a list of numbers.

    l2_norm(\@x)

Inputs: C<x> (array ref): the list of values; finite, not empty. Return: number, in input units.
Errors: C<InvalidInput>, C<field> = C<x>: The list is empty, or a value is NaN or infinite. Give
a finite, non-empty list. C<NoValue>: The norm is too large for the type.

    use Math::RiceMath::Verify qw(l2_norm);
    printf "l2_norm = %.10g\n", l2_norm( [ 3, 4 ] );

=head2 l2_norm_f32

C<l2_norm_f32(\@x)> is the binary32 form of L</l2_norm>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "l2_norm_f32 = %.10g\n", l2_norm_f32( [ 3, 4 ] );

=head2 l1_norm

Tells you the size of a list of numbers as the sum of the absolute values.

    l1_norm(\@x)

Inputs: C<x> (array ref): the list of values; finite, not empty. Return: number, in input units.
Errors: C<InvalidInput>, C<field> = C<x>: The list is empty, or a value is NaN or infinite. Give
a finite, non-empty list. C<NoValue>: The norm is too large for the type.

    use Math::RiceMath::Verify qw(l1_norm);
    printf "l1_norm = %.10g\n", l1_norm( [ 3, -4 ] );

=head2 l1_norm_f32

C<l1_norm_f32(\@x)> is the binary32 form of L</l1_norm>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "l1_norm_f32 = %.10g\n", l1_norm_f32( [ 3, -4 ] );

=head2 rel_l2_error

Tells you how far a list of results is from a list of right answers, as a share of the size of
the right answers.

    rel_l2_error(\@expected, \@got)

Inputs: C<expected> (array ref): the right values; finite, not empty, not all 0. C<got> (array
ref): the values to check; finite; same length as C<expected>. Return: number, no unit. Errors:
C<InvalidInput>, C<field> = C<expected or got>: C<expected> is empty, not finite or all 0, or
C<got> has another length or is not finite. Fix the lists. C<NoValue>: A norm or the quotient is
too large for the type.

    use Math::RiceMath::Verify qw(rel_l2_error);
    printf "rel_l2_error = %.10g\n", rel_l2_error( [ 3, 4 ], [ 3, 4.5 ] );

=head2 rel_l2_error_f32

C<rel_l2_error_f32(\@expected, \@got)> is the binary32 form of L</rel_l2_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "rel_l2_error_f32 = %.10g\n", rel_l2_error_f32( [ 3, 4 ], [ 3, 4.5 ] );

=head2 rel_l1_error

Tells you the error of a list of results as a share of the size of the right list, using the sum
of the absolute values.

    rel_l1_error(\@expected, \@got)

Inputs: C<expected> (array ref): the right values; finite, not empty, not all 0. C<got> (array
ref): the values to check; finite; same length as C<expected>. Return: number, no unit. Errors:
C<InvalidInput>, C<field> = C<expected or got>: C<expected> is empty, not finite or all 0, or
C<got> has another length or is not finite. Fix the lists. C<NoValue>: A norm or the quotient is
too large for the type.

    use Math::RiceMath::Verify qw(rel_l1_error);
    printf "rel_l1_error = %.10g\n", rel_l1_error( [ 2, 2 ], [ 2, 2.5 ] );

=head2 rel_l1_error_f32

C<rel_l1_error_f32(\@expected, \@got)> is the binary32 form of L</rel_l1_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "rel_l1_error_f32 = %.10g\n", rel_l1_error_f32( [ 2, 2 ], [ 2, 2.5 ] );

=head2 rel_max_error

Tells you the worst single error in a list, as a share of the largest right answer.

    rel_max_error(\@expected, \@got)

Inputs: C<expected> (array ref): the right values; finite, not empty, not all 0. C<got> (array
ref): the values to check; finite; same length as C<expected>. Return: number, no unit. Errors:
C<InvalidInput>, C<field> = C<expected or got>: C<expected> is empty, not finite or all 0, or
C<got> has another length or is not finite. Fix the lists. C<NoValue>: A norm or the quotient is
too large for the type.

    use Math::RiceMath::Verify qw(rel_max_error);
    printf "rel_max_error = %.10g\n", rel_max_error( [ 1, 2 ], [ 1, 2.5 ] );

=head2 rel_max_error_f32

C<rel_max_error_f32(\@expected, \@got)> is the binary32 form of L</rel_max_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    printf "rel_max_error_f32 = %.10g\n", rel_max_error_f32( [ 1, 2 ], [ 1, 2.5 ] );

=head2 max_abs_error

Tells you the largest plain error in a list and where it is.

    max_abs_error(\@expected, \@got)

Inputs: C<expected> (array ref): the right values; finite, not empty; may all be 0. C<got>
(array ref): the values to check; finite; same length as C<expected>. Return: hash ref: C<value>
(input units) and C<index> (zero-based). Errors: C<InvalidInput>, C<field> = C<expected or got>:
C<expected> is empty or not finite, or C<got> has another length or is not finite. Fix the
lists. C<NoValue>: A difference is too large for the type.

    use Math::RiceMath::Verify qw(max_abs_error);
    my $r = max_abs_error( [ 1, 2, 3 ], [ 1, 2.5, 3 ] );
    printf "max_abs_error = %.10g at %d\n", $r->{value}, $r->{index};

=head2 max_abs_error_f32

C<max_abs_error_f32(\@expected, \@got)> is the binary32 form of L</max_abs_error>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $r = max_abs_error_f32( [ 1, 2, 3 ], [ 1, 2.5, 3 ] );
    printf "max_abs_error_f32 = %.10g at %d\n", $r->{value}, $r->{index};

=head2 max_ulp_distance

Tells you the largest ULP distance in a list of results, and where it is.

    max_ulp_distance(\@expected, \@got)

Inputs: C<expected> (array ref): the right values; same length as C<got>. C<got> (array ref):
the values to check; same length as C<expected>. Return: hash ref: C<value> (ULP steps) and
C<index> (zero-based). Errors: C<InvalidInput>, C<field> = C<expected or got>: The lists have
different lengths, or a pair has no ULP distance (for example a NaN). Fix the lists.

    use Math::RiceMath::Verify qw(max_ulp_distance);
    my $r = max_ulp_distance( [ 1, 2, 3 ], [ 1, 2.0000000000000004, 3 ] );
    printf "max_ulp_distance = %d at %d\n", $r->{value}, $r->{index};

=head2 max_ulp_distance_f32

C<max_ulp_distance_f32(\@expected, \@got)> is the binary32 form of L</max_ulp_distance>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $r = max_ulp_distance_f32( [ 1, 2, 3 ], [ 1, 2.0000000000000004, 3 ] );
    printf "max_ulp_distance_f32 = %d at %d\n", $r->{value}, $r->{index};

=head2 write_summary

Writes the score as one short line of text.

    write_summary($writer, $score)

Inputs: C<w> (code ref): where to write the text; a Perl writer receives byte chunks. C<score>
(hash ref): the score to write; in Perl: C<tiers> (three tolerances), C<axis>, C<lo>, C<hi> and
C<cases>. Return: integer: the number of bytes written. Errors: C<Io>: The writer gave an error.
C<InvalidInput>, C<field> = C<score>: The score is not valid. Fix its fields.

    use Math::RiceMath::Verify qw(write_summary);
    my $score = {
        tiers => [ { kind => 1, ulps => 0 }, { kind => 1, ulps => 2 }, { kind => 1, ulps => 2 } ],
        axis  => 0, lo => 0, hi => 10,
        cases => [
            { index => 0, input => 1.0, expected => 1.0, got => 1.0 },
            { index => 1, input => 2.0, expected => 2.0, got => 2.0000000000000004 },
        ],
    };
    my $text = q{};
    write_summary( sub { $text .= $_[0] }, $score );
    print +( split /;/, $text )[0], "\n";

=head2 write_summary_f32

C<write_summary_f32($writer, $score)> is the binary32 form of L</write_summary>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    write_summary_f32($writer, $score); # $score has the layout shown above.

=head2 write_markdown

Writes the score as a table for a person to read.

    write_markdown($writer, $title, $score)

Inputs: C<w> (code ref): where to write the text; a Perl writer receives byte chunks. C<title>
(string): the name of the table; any text. C<score> (hash ref): the score to write; as for
C<write_summary>. Return: integer: the number of bytes written. Errors: C<Io>: The writer gave
an error. C<InvalidInput>, C<field> = C<score>: The score is not valid. Fix its fields.

    use Math::RiceMath::Verify qw(write_markdown);
    my $score = {
        tiers => [ { kind => 1, ulps => 0 }, { kind => 1, ulps => 2 }, { kind => 1, ulps => 2 } ],
        axis  => 0, lo => 0, hi => 10,
        cases => [
            { index => 0, input => 1.0, expected => 1.0, got => 1.0 },
            { index => 1, input => 2.0, expected => 2.0, got => 2.0000000000000004 },
        ],
    };
    my $text = q{};
    write_markdown( sub { $text .= $_[0] }, 'demo', $score );
    print +( split /\n/, $text )[0], "\n";

=head2 write_markdown_f32

C<write_markdown_f32($writer, $title, $score)> is the binary32 form of L</write_markdown>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    write_markdown_f32($writer, $title, $score); # $score has the layout shown above.

=head2 parse_table

Reads a table of test data from text.

    parse_table($text)

Inputs: C<text> (string): the text of the table; C<#> lines at the top are the header; then one
line of column names (not empty, not repeated); then records with tab-separated fields. Return:
hash ref with three counts (integers): C<columns> is the number of columns, C<header> is the
number of C<#> header lines, and C<records> is the number of data lines. Errors: C<Format>: A
line has a wrong form: no column line, an empty or repeated column name, or a record with the
wrong number of fields. Fix the text at that line.

    use Math::RiceMath::Verify qw(parse_table);
    my $table = parse_table("# demo\nx\ty\n1\t2\n3\t4\n");
    printf "columns = %d, records = %d\n", $table->{columns}, $table->{records};

=head2 parse_table_f32

C<parse_table_f32($text)> is the binary32 form of L</parse_table>.
Use the same input limits, return layout, and errors described there.
This alias processes text and has the same result as the plain form.

    my $table = parse_table_f32("# demo\nx\ty\n1\t2\n3\t4\n");
    printf "columns = %d, records = %d\n", $table->{columns}, $table->{records};

=head2 read_file

Reads a file into text.

    read_file($path)

Inputs: C<path> (string): the path of the file; UTF-8 text. Return: the file bytes, as a string.
Errors: C<Io>: The file is missing, unreadable or not UTF-8. Check the path and the file.

    use Math::RiceMath::Verify qw(read_file);
    use File::Temp qw(tempfile);
    my ( $fh, $path ) = tempfile( UNLINK => 1 );
    print {$fh} "x\n1\n";
    close $fh;
    printf "%d bytes\n", length read_file($path);

=head2 read_file_f32

C<read_file_f32($path)> is the binary32 form of L</read_file>.
Use the same input limits, return layout, and errors described there.
This alias processes text and has the same result as the plain form.

    use File::Temp qw(tempfile);
    my ( $fh, $path ) = tempfile( UNLINK => 1 );
    print {$fh} "x\n1\n";
    close $fh;
    printf "%d bytes\n", length read_file_f32($path);

=head2 parse_f64

Reads a decimal number from text and gives a 64-bit float.

    parse_f64($text)

Inputs: C<text> (string): a number in the usual form; for example C<1.5>, C<-2e10>, C<inf> or
C<nan>; upper and lower case are allowed. Return: number: the nearest float to the number.
Errors: C<InvalidInput>, C<field> = C<text>: The text is not a number. Fix the text.

    use Math::RiceMath::Verify qw(parse_f64);
    printf "parse_f64 = %.10g\n", parse_f64('2.5');

=head2 parse_f32

Reads a decimal number from text and gives a 32-bit float.

    parse_f32($text)

Inputs: C<text> (string): a number in the usual form; for example C<1.5>, C<-2e10>, C<inf> or
C<nan>; upper and lower case are allowed. Return: number: the nearest float to the number.
Errors: C<InvalidInput>, C<field> = C<text>: The text is not a number. Fix the text.

    use Math::RiceMath::Verify qw(parse_f32);
    printf "parse_f32 = %.10g\n", parse_f32('2.5');

=head2 growth_fit

Fits a line to the error of a function against the size of the problem, on a log scale. The
slope tells you how fast the error grows.

    growth_fit(\@sizes, \@errors)

Inputs: C<sizes> (array ref): the sizes of the problems; finite, above 0; same length as
C<errors>. C<errors> (array ref): the measured errors; finite, above 0. Return: hash ref:
C<exponent> (the slope) and C<intercept>. Errors: C<InvalidInput>, C<field> = C<sizes or
errors>: A list is too short, has another length, or has a value that is not finite or not above
0. Fix the lists. C<NoValue>: The fit is not finite.

    use Math::RiceMath::Verify qw(growth_fit);
    my $fit = growth_fit( [ 1, 2, 4, 8 ], [ 2, 4, 8, 16 ] );
    printf "slope = %.6g, intercept = %.6g\n", $fit->{exponent}, $fit->{intercept};

=head2 growth_fit_f32

C<growth_fit_f32(\@sizes, \@errors)> is the binary32 form of L</growth_fit>.
Use the same input limits, return layout, and errors described there.
Float values use binary32; coordinates and oracle values stay binary64.

    my $fit = growth_fit_f32( [ 1, 2, 4, 8 ], [ 2, 4, 8, 16 ] );
    printf "slope = %.6g, intercept = %.6g\n", $fit->{exponent}, $fit->{intercept};

=head1 ERRORS

A failed call throws an object. Catch it with C<eval>. Test the class with
C<< $error->isa('Math::RiceMath::Verify::Error') >>.
Every class below inherits from L<Math::RiceMath::Verify::Error>.

=over 4

=item C<Math::RiceMath::Verify::Error::InvalidInput>

An argument is outside its domain. C<field> names the argument.

=item C<Math::RiceMath::Verify::Error::NoValue>

The inputs are valid, but the result is not finite in its type.

=item C<Math::RiceMath::Verify::Error::Format>

Table text has a wrong form. C<index> gives the line when present.

=item C<Math::RiceMath::Verify::Error::Io>

A file cannot be read, a file is not UTF-8, or a writer threw an exception.

=item C<Math::RiceMath::Verify::Error::NullPointer>

The C library reports a null pointer (kind 5).

=item C<Math::RiceMath::Verify::Error::Panic>

The C library reports an internal panic (kind 6).

=item C<Math::RiceMath::Verify::Error::UnknownError>

The C library reports an unknown error (kind 7).

=item C<Math::RiceMath::Verify::Error::LibraryNotFound>

The native library was not found. C<field> names C<RICEMATH_VERIFY_LIB>.
C<reason> includes the override, platform filenames, and the release URL.

=back

All objects provide C<status>, C<kind>, C<kind_name>, C<position>, C<field>,
and C<reason> readers. C<status> is the full C error code.
C<kind> is its low byte. C<position> is the code shifted right by 8.
It identifies the C argument position, including C length arguments.
C<expected>, C<found>, C<index>, C<expected_value>, and C<found_value> return
C<undef> unless the C library set that field. C<message> returns readable text.
String conversion also calls C<message>.
For C<LibraryNotFound>, C<status> and C<kind> are C<undef>, C<position> is 0,
and C<kind_name> is C<library_not_found>.

    use Math::RiceMath::Verify qw(parse_f64);
    if (!eval { parse_f64('2.5x'); 1 }) {
        my $error = $@;
        print $error->kind_name, "\n"
            if ref $error && $error->isa('Math::RiceMath::Verify::Error');
    }

A wrong argument count throws a plain C<croak> message, rather than an object.
A score without exactly three tiers also throws a plain C<croak> message.

=head1 NUMBER TYPES AND ACCURACY

Plain function names use binary64. C<_f32> names convert float inputs to
binary32 first. Oracle values and input coordinates remain binary64.
Results are Perl numbers. Integer distances and counts use the C integer types;
do not convert them to floats if you need to keep their integer value.
Vectors are array refs. Text is a Perl string sent as UTF-8.
C<read_file> returns bytes. C<ulp_distance> and C<first_passing> return C<undef>
when no result exists. Indices are zero-based.

A tolerance is a hash ref with C<kind> (0 for absolute and relative limits,
1 for ULPs), C<abs>, C<rel>, and C<ulps>. Missing fields default to 0.
A score is a hash ref with C<tiers> (exactly three tolerances), C<axis>
(0 linear, 1 log10), C<lo>, C<hi>, and C<cases>. Each case is a hash ref with
C<index>, C<input>, C<expected>, and C<got>.
Axis bounds must be finite with C<lo E<lt> hi>. Log10 bounds must be positive.
A writer is a code ref that receives byte chunks. A thrown exception becomes
an C<Io> error. Writers return the total byte count.

The module adds no formula of its own. Results come from the Rust core through
the C library, in binary64 or binary32. The Perl tests replay reference rows
and check each result against its row's bound. They do not record a largest
error. No additional accuracy guarantee is made by this binding.

=head1 SEE ALSO

L<Math::RiceMath::Verify::Error>, L<Math::RiceMath::Verify::FFI>,
L<Math::RiceMath>, L<FFI::Platypus>,
L<https://github.com/ricemath/ricemath-verify/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

The Rust operations C<parse_expect>, C<list>, C<write_repr_f64>,
C<write_repr_f32>, C<x_bin>, C<error_bin>, C<merge_histograms>,
C<histogram_total>, and C<error_quantile> are not bound by this module.

=head1 SUPPORT

Report problems or ask questions at
L<https://github.com/ricemath/ricemath-verify/issues>.
See the CPAN page at L<https://metacpan.org/pod/Math::RiceMath::Verify>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See L<https://github.com/ricemath/ricemath-verify/blob/HEAD/LICENSE-MIT>
and L<https://github.com/ricemath/ricemath-verify/blob/HEAD/LICENSE-APACHE>.
L<https://justanyone.com> is the author's home page.

=cut
