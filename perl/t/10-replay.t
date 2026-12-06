package main;
use 5.020;
use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib";
use Test2::V0;
use Replay ();

# Given RICEMATH_VERIFY_RESULTS unset or empty, when the path is read, then it dies naming the variable.
like( dies { Replay::results_path( {} ) },                           qr/RICEMATH_VERIFY_RESULTS/msx, 'unset' );
like( dies { Replay::results_path( { RICEMATH_VERIFY_RESULTS => q{} } ) }, qr/RICEMATH_VERIFY_RESULTS/msx, 'empty' );

# Given the fixture results file, when each R line runs through the public subs, then status, bits and field agree.
my $path = Replay::results_path( \%ENV );
open my $handle, '<', $path or die "cannot open $path: $!\n";
my ( $count, $end, $unbound, @differences, %seen, %replayed );
while ( my $line = <$handle> ) {
    chomp $line;
    die "data after END\n" if defined $end;
    if ( $line =~ /\AEND\ (\d+)\z/msx ) { $end = $1; next }
    my ( $tag, $type, $function, $id, $input, $output, $status, $field ) = split /\t/msx, $line;
    die "bad line $line\n" if !defined $field || $tag ne 'R';
    $count++;
    $seen{$function}++;
    my $name = ( Replay::names() )[$function];
    if ( !Replay::is_bound($name) ) { $unbound++; next }
    $replayed{$function}++;
    my @got = Replay::run_line( $type, $function, $input );
    my @want = ( $status, $output, $field );
    next if "@got" eq "@want";
    push @differences, "$id $name $type got [@got] want [@want]";
}
close $handle or die "cannot close $path: $!\n";

# Given the file, when counted, then the R count equals END and every function has a line.
is( $count, $end, 'R lines equal END' );
is( [ sort { $a <=> $b } keys %seen ], [ 0 .. scalar( () = Replay::names() ) - 1 ], 'every function has a line' );
my @bound = grep { Replay::is_bound( ( Replay::names() )[$_] ) } 0 .. scalar( () = Replay::names() ) - 1;
is( [ sort { $a <=> $b } keys %replayed ], \@bound, 'every bound function was replayed' );
note "replayed lines: ", $count - $unbound, ' of ', $count, "; lines of unbound functions: $unbound";
note "differences: ", scalar @differences;
note $_ for @differences[ 0 .. ( @differences > 10 ? 9 : $#differences ) ];
is( \@differences, [], 'every replayed line has the same status, bits and field' );
done_testing;
