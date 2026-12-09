# Perl

## Status

`perl/` is the Perl distribution `Math-RiceMath-Verify` (module `Math::RiceMath::Verify`, version 0.1.1).
It is not on CPAN and there is no upload. It needs Perl 5.20 or later, `FFI::Platypus` 2.00 or later at
run time and `Test2::V0` for the tests.

## Why this route

`FFI::Platypus` calls the existing shared C library without an XS build or a second implementation of
the scoring formulas. The C library calls the Rust core. Perl owns the argument buffers and copies the
result and the error detail before it returns. See [c-api.md](c-api.md) for the C boundary rules.

## Setup

From the repository root, build the C shared library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-verify-capi
perl -Iperl/lib perl/examples/example.pl
```

By default the module loads `target/release/libricemath_verify_capi.so` (`.dylib` on macOS). Set
`RICEMATH_VERIFY_LIB` to the path of the shared library to override that lookup. A missing library
throws `Math::RiceMath::Verify::Error::LibraryNotFound` with the explicit and the default path.

## API

Import names with `use Math::RiceMath::Verify qw(name ...)`; every name below is in `@EXPORT_OK`.
The `_f32` form converts the inputs to binary32; other forms use binary64. Vectors are array refs and
text is a Perl string, sent as UTF-8. A tolerance is a hash ref with `kind` (0 abs/rel, 1 ULPs), `abs`,
`rel` and `ulps`; missing fields are zero. A score is a hash ref with `tiers` (three tolerances),
`axis` (0 linear, 1 log10), `lo`, `hi` and `cases` (hash refs with `index`, `input`, `expected`, `got`).
A writer is a code ref that receives byte chunks; an exception it throws becomes an `Io` error.

| Function | Arguments | Result |
|---|---|---|
| `class`, `class_f32` | `x` | class code (integer) |
| `class_match`, `class_match_f32` | `expected`, `got` | integer |
| `abs_error`, `abs_error_f32` | `expected`, `got` | number |
| `rel_error`, `rel_error_f32` | `expected`, `got` | number |
| `ulp_distance`, `ulp_distance_f32` | `a`, `b` | integer, or `undef` when undefined |
| `ulp_size`, `ulp_size_f32` | `x` | number |
| `parse_f64` | `text` | number |
| `parse_f32` | `text` | number |
| `ulp_error`, `ulp_error_f32` | `oracle`, `got` | number |
| `signed_ulp_error`, `signed_ulp_error_f32` | `oracle`, `got` | number |
| `max_ulp_error`, `max_ulp_error_f32` | `oracle` (array ref), `got` (array ref) | hash ref `value`, `index` |
| `parse_table`, `parse_table_f32` | `text` | hash ref `columns`, `header`, `records` |
| `read_file`, `read_file_f32` | `path` | file bytes |
| `check`, `check_f32` | `tolerance`, `expected`, `got` | integer |
| `first_passing`, `first_passing_f32` | `tiers` (array ref), `expected`, `got` | tier index, or `undef` |
| `min_abs`, `min_abs_f32` | `expected`, `got` | number |
| `min_rel`, `min_rel_f32` | `expected`, `got` | number |
| `growth_fit`, `growth_fit_f32` | `sizes`, `errors` (array refs) | hash ref `exponent`, `intercept` |
| `write_summary`, `write_summary_f32` | `w` (writer), `score` | byte count |
| `write_markdown`, `write_markdown_f32` | `w` (writer), `title`, `score` | byte count |
| `l2_norm`, `l2_norm_f32` | `x` (array ref) | number |
| `rel_l2_error`, `rel_l2_error_f32` | `expected`, `got` (array refs) | number |
| `rel_max_error`, `rel_max_error_f32` | `expected`, `got` (array refs) | number |
| `max_abs_error`, `max_abs_error_f32` | `expected`, `got` (array refs) | hash ref `value`, `index` |
| `l1_norm`, `l1_norm_f32` | `x` (array ref) | number |
| `rel_l1_error`, `rel_l1_error_f32` | `expected`, `got` (array refs) | number |
| `max_ulp_distance`, `max_ulp_distance_f32` | `expected`, `got` (array refs) | hash ref `value`, `index` |

The unbound Rust operations are `parse_expect`, `list`, `write_repr_f64`, `write_repr_f32`, `x_bin`,
`error_bin`, `merge_histograms`, `histogram_total` and `error_quantile`: they have no C exports.

## Errors

A non-zero C code throws an object of `Math::RiceMath::Verify::Error` or of one of its subclasses
`InvalidInput`, `NoValue`, `Format`, `Io`, `NullPointer`, `Panic`, `UnknownError` (C kinds 1 to 7) and
`LibraryNotFound` (library loading, no C detail). Catch it with `eval` and test it with `->isa`. The
readers are `status` (the C code), `kind`, `kind_name`, `position`, `field` and `reason`; the numeric
fields `expected`, `found`, `index`, `expected_value` and `found_value` return `undef` unless the C
detail marks them present. The position is the C code shifted right by 8 bits, as the C library
reports it. A wrong argument count dies with a `croak` message.

## Lint and tests

The gate runs these Perl steps over every `.pm`, `.t`, `.pl` and `Makefile.PL` file under `perl/`:
`perl -c` and `podchecker`; `perlcritic` at severity 3 with `perl/.perlcriticrc`; `perltidy` with
`perl/.perltidyrc` (no change); and `prove -I perl/lib -r perl/t`. A lint exception is written as

```text
## no critic (Policy::Name) -- reason
```

with a named policy and a reason; the gate rejects an exception without them.
`perl/t/20-docs.t` runs the example and compares its output with the block below, and compares the
`perl` block below with the script. `perl/t/21-dist.t` runs `perl Makefile.PL`, `make distcheck` and
`make dist` in a temporary copy outside the tree.

## Example

`perl/examples/example.pl` calls five functions and catches two errors with `eval` and `->isa`. Run it
with the setup command above.

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use 5.020;
use strict;
use warnings;

use Carp qw(croak);

use Math::RiceMath::Verify qw(abs_error ulp_distance l2_norm parse_f64 rel_error_f32 max_abs_error);

printf "abs_error(1, 1.25) = %.15g\n", abs_error( 1.0, 1.25 );
my $distance = ulp_distance( 1.0, 1.0000000000000002 );
printf "ulp_distance(1, 1 + eps) = %s present %d\n", $distance // 'undef',
    defined $distance ? 1 : 0;
printf "l2_norm({3, 4}) = %.15g\n",      l2_norm( [ 3.0, 4.0 ] );
printf "parse_f64(\"2.5\") = %.15g\n",   parse_f64('2.5');
printf "rel_error_f32(1, 1.1) = %.6g\n", rel_error_f32( 1.0, 1.1 );

if ( !eval { parse_f64('2.5x'); 1 } ) {
    my $error = $@;
    croak $error if !( ref $error && $error->isa('Math::RiceMath::Verify::Error') );
    printf "parse_f64(\"2.5x\") code %d kind %d (%s)\n", $error->status, $error->kind,
        $error->kind_name;
    printf "position %d field \"%s\" reason \"%s\"\n", $error->position, $error->field,
        $error->reason;
}
if ( !eval { max_abs_error( [ 3.0, 4.0 ], [ 3.0, 4.0, 5.0 ] ); 1 } ) {
    my $error = $@;
    croak $error if !( ref $error && $error->isa('Math::RiceMath::Verify::Error::InvalidInput') );
    printf "max_abs_error with 2 and 3 values: code %d kind %s position %d field \"%s\"\n",
        $error->status, $error->kind_name, $error->position, $error->field;
}
```

<!-- expected output of perl/examples/example.pl -->
```text
abs_error(1, 1.25) = 0.25
ulp_distance(1, 1 + eps) = 1 present 1
l2_norm({3, 4}) = 5
parse_f64("2.5") = 2.5
rel_error_f32(1, 1.1) = 0.1
parse_f64("2.5x") code 257 kind 1 (invalid_input)
position 1 field "text" reason "invalid f64 text"
max_abs_error with 2 and 3 values: code 769 kind invalid_input position 3 field "got"
```
