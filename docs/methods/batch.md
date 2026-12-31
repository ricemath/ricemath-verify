# Batch adapters

## abs_error_batch

Calls `abs_error` at each index without changing its arithmetic.
Lengths must match before output is written. Failed elements receive NaN;
the first zero-based failing index and the unchanged scalar error are returned
after all entries are evaluated. Empty batches succeed. This adapter is a
repository definition, with no new numerical formula or external source.

## rel_error_batch

Calls `rel_error` at each index without changing its arithmetic.
Lengths must match before output is written. Failed elements receive NaN;
the first zero-based failing index and the unchanged scalar error are returned
after all entries are evaluated. Empty batches succeed. This adapter is a
repository definition, with no new numerical formula or external source.

## ulp_size_batch

Calls `ulp_size` at each index without changing its arithmetic.
Lengths must match before output is written. Failed elements receive NaN;
the first zero-based failing index and the unchanged scalar error are returned
after all entries are evaluated. Empty batches succeed. This adapter is a
repository definition, with no new numerical formula or external source.

## ulp_error_batch

Calls `ulp_error` at each index without changing its arithmetic.
Lengths must match before output is written. Failed elements receive NaN;
the first zero-based failing index and the unchanged scalar error are returned
after all entries are evaluated. Empty batches succeed. This adapter is a
repository definition, with no new numerical formula or external source.

## signed_ulp_error_batch

Calls `signed_ulp_error` at each index without changing its arithmetic.
Lengths must match before output is written. Failed elements receive NaN;
the first zero-based failing index and the unchanged scalar error are returned
after all entries are evaluated. Empty batches succeed. This adapter is a
repository definition, with no new numerical formula or external source.

