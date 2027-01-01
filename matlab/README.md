# MATLAB and Octave

The `ricemath.verify` package calls the C library through one MEX gateway.
See [the language page](../docs/matlab.md) for build steps and the full API.

The scalar helpers `error_bin(bins, uint64_ulps, present)`, `x_bin(axis, bins, x)`,
`parse_expect(text)`, and `write_repr_f64(x)` preserve C record fields and copy returned UTF-8 text.
Use two outputs, `[result, err]`, to receive a library error as a value.
