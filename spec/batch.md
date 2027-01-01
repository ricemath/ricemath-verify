# Batch adapter contract

These five f64 adapters preserve the existing scalar specifications: abs_error,
rel_error, ulp_size, fractional::ulp_error and fractional::signed_ulp_error.
No new numerical formula or fixture value is introduced.

Given equal-length inputs and output, when a batch runs, then each successful
element has the scalar result bits. Given element failures, when the batch runs,
then all failed outputs are NaN, all remaining entries are evaluated, and the
first zero-based index and original scalar Error are returned.
Given unequal lengths, when a batch runs, then output is untouched and the
mismatching argument, expected length and found length are returned.

Tests in tests/batch.rs cover lengths 0, 1, 63, 64, 65 and 200; either argument
containing a single NaN or infinity; domain errors, overflow, signed zeros,
multiple failures and every length mismatch.
Route O and route X reuse the scalar oracle fixtures through tests/common;
route P compares batch and scalar bits and error ordering.
