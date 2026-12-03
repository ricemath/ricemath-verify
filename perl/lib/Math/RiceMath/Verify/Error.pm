package Math::RiceMath::Verify::Error;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);
use overload q{""} => \&message, fallback => 1;

our $VERSION = '0.1.0';

my @KIND_NAMES
    = qw(ok invalid_input no_value format io null_pointer panic unknown_error);
my @NUMBERS = qw(expected found index expected_value found_value);
my @SUBS    = qw(InvalidInput NoValue Format Io NullPointer Panic UnknownError);

## no critic (Modules::ProhibitMultiplePackages) -- the C kinds are tag classes made in one loop
for my $name ( @SUBS, 'LibraryNotFound' ) {
    my $class = __PACKAGE__ . q{::} . $name;
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the loop sets the parent of each tag class
    no strict 'refs';
    @{ $class . '::ISA' } = (__PACKAGE__);
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    $class = ref $class || $class;
    if ( $class eq __PACKAGE__ && defined $arg{status} ) {
        my $kind = $arg{status} & 255;
        $class = __PACKAGE__ . q{::} . $SUBS[ $kind - 1 ] if $kind >= 1 && $kind <= @SUBS;
    }
    croak( $class->new(%arg) );
}

sub from_detail {
    my ( $class, $detail ) = @_;
    my $code = $detail->code;
    my $set  = $detail->set;
    my %arg  = ( status => $code, field => $detail->field, reason => $detail->reason );
    for my $bit ( 0 .. $#NUMBERS ) {
        my $method = $NUMBERS[$bit];
        $arg{$method} = $detail->$method if $set & ( 1 << $bit );
    }
    return $class->throw(%arg);
}

sub status   { return $_[0]{status} }
sub field    { return $_[0]{field} }
sub reason   { return $_[0]{reason} }
sub position { return defined $_[0]{status} ? $_[0]{status} >> 8 : 0 }

sub kind {
    my ($self) = @_;
    return defined $self->{status} ? $self->{status} & 255 : undef;
}

sub kind_name {
    my ($self) = @_;
    my $kind = $self->kind;
    return defined $kind ? ( $KIND_NAMES[$kind] // 'unknown_error' ) : 'library_not_found';
}

for my $number (@NUMBERS) {
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- the loop installs one reader per number field
    no strict 'refs';
    *{ __PACKAGE__ . q{::} . $number } = sub { return $_[0]{$number} };
}

sub message {
    my ($self) = @_;
    my $text = $self->kind_name;
    $text .= ": $self->{reason}" if defined $self->{reason} && length $self->{reason};
    $text .= " (argument $self->{field})" if defined $self->{field} && length $self->{field};
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::Verify::Error - error classes of Math::RiceMath::Verify

=head1 SYNOPSIS

    use Math::RiceMath::Verify qw(parse_f64);
    my $x = eval { parse_f64('2.5x') };
    print $@->kind_name, q{ }, $@->field if ref $@;

=head1 DESCRIPTION

Each non-zero code of the C library throws an object of a subclass of this
class: C<InvalidInput>, C<NoValue>, C<Format>, C<Io>, C<NullPointer>,
C<Panic> and C<UnknownError>. C<LibraryNotFound> is thrown when the shared
library is missing. The object stringifies to its message.

=head1 METHODS

=over 4

=item throw(%fields)

Throws the subclass that matches C<status>.

=item status, kind, kind_name, position

The full code, the code in the low byte, its name, and the one-based position
of the parameter at fault (0 when none).

=item field, reason

The argument name and the explanation from the C detail.

=item expected, found, index, expected_value, found_value

The numbers of the C detail. A number that the C detail does not mark as set is
undef.

=item message

The text of the stringified object.

=back

=head1 LICENSE

MIT OR Apache-2.0. You may use this software under either license.

=cut
