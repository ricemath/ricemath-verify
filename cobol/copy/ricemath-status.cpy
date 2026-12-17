*> Status codes and constants of capi/include/ricemath_verify.h.
*> A status is 0 for success. Kind = MOD(status, 256).
*> Parameter at fault (one-based, 0 = none) = status / 256.
78 RM-VERIFY-OK                    VALUE 0.
78 RM-VERIFY-INVALID-INPUT         VALUE 1.
78 RM-VERIFY-NO-VALUE              VALUE 2.
78 RM-VERIFY-FORMAT                VALUE 3.
78 RM-VERIFY-IO                    VALUE 4.
78 RM-VERIFY-NULL-POINTER          VALUE 5.
78 RM-VERIFY-PANIC                 VALUE 6.
78 RM-VERIFY-UNKNOWN-ERROR         VALUE 7.
78 RM-VERIFY-DETAIL-EXPECTED       VALUE 1.
78 RM-VERIFY-DETAIL-FOUND          VALUE 2.
78 RM-VERIFY-DETAIL-INDEX          VALUE 4.
78 RM-VERIFY-DETAIL-EXPECTED-VALUE VALUE 8.
78 RM-VERIFY-DETAIL-FOUND-VALUE    VALUE 16.
