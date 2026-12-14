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

Math::RiceMath::Verify - Perl bindings for the RiceMath verification C library

=head1 DESCRIPTION

FFI::Platypus calls; C<_f32> selects single precision. C<max_ulp_error> returns
a hash ref (C<value>, C<index>); C<ulp_distance> returns undef when undefined.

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

=item parse_table(text), parse_table_f32(text), read_file(path), read_file_f32(path), check(tolerance, expected, got), check_f32(tolerance, expected, got), first_passing(tiers, expected, got), first_passing_f32(tiers, expected, got)

=item min_abs(expected, got), min_abs_f32(expected, got), min_rel(expected, got), min_rel_f32(expected, got), growth_fit(sizes, errors), growth_fit_f32(sizes, errors), write_summary(w, score), write_summary_f32(w, score)

=item write_markdown(w, title, score), write_markdown_f32(w, title, score), l2_norm(x), l2_norm_f32(x), rel_l2_error(expected, got), rel_l2_error_f32(expected, got), rel_max_error(expected, got), rel_max_error_f32(expected, got)

=item max_abs_error(expected, got), max_abs_error_f32(expected, got), l1_norm(x), l1_norm_f32(x), rel_l1_error(expected, got), rel_l1_error_f32(expected, got), max_ulp_distance(expected, got), max_ulp_distance_f32(expected, got)

=back

Tolerances are hash refs with C<kind> (0 AbsRel, 1 Ulps), C<abs>, C<rel>, C<ulps>;
missing fields default to zero. Tiers and vectors are array refs. Scores contain
C<tiers> (three tolerances), C<axis> (0 linear, 1 log10), C<lo>, C<hi>, and C<cases>
(an array of hash refs with C<index>, C<input>, C<expected>, C<got>).
Results: tables have C<columns>, C<header>, C<records>; growth fits have C<exponent>, C<intercept>;
maxima have C<value>, C<index>. C<first_passing> returns an index or undef; C<read_file> returns bytes.
Writers take a code ref receiving byte chunks and return the byte count; thrown exceptions become C<Io>.


=head1 NOT YET BOUND

Outside this Perl binding row: C<parse_expect>, C<list>,
C<write_repr_f64>, C<write_repr_f32>, C<x_bin>, C<error_bin>,
C<merge_histograms>, C<histogram_total>, C<error_quantile>.

=head1 ERRORS

A non-zero code throws a subclass of L<Math::RiceMath::Verify::Error> with the
fields of the C detail; a missing library throws its C<LibraryNotFound>.

=cut
