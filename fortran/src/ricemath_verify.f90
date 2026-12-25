!> Fortran binding of the ricemath verify C library (capi/include/ricemath_verify.h).
!> Each function returns a status code: 0 is success, any other value is an error kind
!> in its low 8 bits and the one-based position of the faulty argument above them.
module ricemath_verify
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_NO_VALUE = 2, RM_FORMAT = 3, &
                                RM_IO = 4, RM_NULL_POINTER = 5, RM_PANIC = 6, RM_UNKNOWN_ERROR = 7
  integer, parameter, public :: RM_ABS_REL = 0, RM_ULPS = 1

  !> Tolerance: kind RM_ABS_REL (abs, rel) or RM_ULPS (ulps).
  type, bind(c), public :: rm_tolerance
    integer(c_int32_t) :: kind = 0
    real(c_double) :: abs = 0.0_c_double
    real(c_double) :: rel = 0.0_c_double
    integer(c_int64_t) :: ulps = 0
  end type rm_tolerance

  type, bind(c) :: detail_t
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected, found, index
    real(c_double) :: expected_value, found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type detail_t

  type, bind(c) :: max_t
    real(c_double) :: value
    integer(c_size_t) :: index
  end type max_t

  type, bind(c) :: tier_t
    integer(c_size_t) :: value
    integer(c_int32_t) :: present
  end type tier_t

  type, bind(c) :: growth_t
    real(c_double) :: exponent, intercept
  end type growth_t

  type, bind(c), public :: rm_tolerance_f32
    integer(c_int32_t) :: kind = 0
    real(c_float) :: abs = 0.0_c_float
    real(c_float) :: rel = 0.0_c_float
    integer(c_int64_t) :: ulps = 0
  end type rm_tolerance_f32

  !> Axis of a histogram: kind 0 is linear, 1 is log10.
  type, bind(c), public :: rm_axis
    integer(c_int32_t) :: kind = 0
    real(c_double) :: lo = 0.0_c_double
    real(c_double) :: hi = 1.0_c_double
  end type rm_axis

  !> A histogram case: the input x, and its ULP distance when present is 1 (0 means no distance).
  type, bind(c), public :: rm_hist_case
    real(c_double) :: x = 0.0_c_double
    integer(c_int64_t) :: ulps = 0
    integer(c_int32_t) :: present = 0
  end type rm_hist_case

  type, bind(c), public :: rm_case
    integer(c_size_t) :: index
    real(c_double) :: input
    real(c_double) :: expected, got
  end type rm_case

  type, bind(c) :: score_t
    type(rm_tolerance) :: tiers(3)
    integer(c_int32_t) :: axis
    real(c_double) :: lo, hi
    type(c_ptr) :: cases
    integer(c_size_t) :: len
  end type score_t

  type, bind(c), public :: rm_case_f32
    integer(c_size_t) :: index
    real(c_double) :: input
    real(c_float) :: expected, got
  end type rm_case_f32

  type, bind(c) :: score_t_f32
    type(rm_tolerance_f32) :: tiers(3)
    integer(c_int32_t) :: axis
    real(c_double) :: lo, hi
    type(c_ptr) :: cases
    integer(c_size_t) :: len
  end type score_t_f32

  type, bind(c) :: growth_f32_t
    real(c_float) :: exponent, intercept
  end type growth_f32_t

  type, bind(c) :: max_f32_t
    real(c_float) :: value
    integer(c_size_t) :: index
  end type max_f32_t

  type, bind(c) :: dist_t
    integer(c_int64_t) :: value
    integer(c_size_t) :: index
  end type dist_t

  type, bind(c) :: text_t
    type(c_ptr) :: data
    integer(c_size_t) :: len
  end type text_t

  type, bind(c) :: expect_t
    integer(c_int32_t) :: kind
    type(c_ptr) :: data
    integer(c_size_t) :: len
    integer(c_size_t) :: line
  end type expect_t

  type, bind(c) :: table_t
    integer(c_size_t) :: columns, header, records
  end type table_t

  type, bind(c) :: xbin_t
    integer(c_int32_t) :: kind
    integer(c_size_t) :: index
  end type xbin_t

  type :: sink_t
    character(len=:), allocatable :: text
  end type sink_t

  interface
    function c_class(x, out, d) bind(c, name="rm_verify_class") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: x
      integer(c_int32_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_class_match(e, g, out, d) bind(c, name="rm_verify_class_match") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: e, g
      integer(c_int32_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_abs_error(e, g, out, d) bind(c, name="rm_verify_abs_error") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: e, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_error(e, g, out, d) bind(c, name="rm_verify_rel_error") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: e, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_distance(a, b, out, present, d) bind(c, name="rm_verify_ulp_distance") result(r)
      import :: c_double, c_int32_t, c_int64_t, detail_t
      real(c_double), value :: a, b
      integer(c_int64_t), intent(out) :: out
      integer(c_int32_t), intent(out) :: present
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_size(x, out, d) bind(c, name="rm_verify_ulp_size") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_error(o, g, out, d) bind(c, name="rm_verify_ulp_error") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: o, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_signed_ulp_error(o, g, out, d) bind(c, name="rm_verify_signed_ulp_error") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: o, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_parse_f64(t, n, out, d) bind(c, name="rm_verify_parse_f64") result(r)
      import :: c_char, c_size_t, c_double, c_int32_t, detail_t
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_check(tol, e, g, out, d) bind(c, name="rm_verify_check") result(r)
      import :: c_double, c_int32_t, detail_t, rm_tolerance
      type(rm_tolerance), intent(in) :: tol
      real(c_double), value :: e, g
      integer(c_int32_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_first_passing(tiers, n, e, g, out, d) bind(c, name="rm_verify_first_passing") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t, rm_tolerance, tier_t
      type(rm_tolerance), intent(in) :: tiers(*)
      integer(c_size_t), value :: n
      real(c_double), value :: e, g
      type(tier_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_min_abs(e, g, out, d) bind(c, name="rm_verify_min_abs") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: e, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_min_rel(e, g, out, d) bind(c, name="rm_verify_min_rel") result(r)
      import :: c_double, c_int32_t, detail_t
      real(c_double), value :: e, g
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_l2_norm(x, n, out, d) bind(c, name="rm_verify_l2_norm") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_l1_norm(x, n, out, d) bind(c, name="rm_verify_l1_norm") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t
      real(c_double), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_l2(e, ne, g, ng, out, d) bind(c, name="rm_verify_rel_l2_error") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t
      real(c_double), intent(in) :: e(*), g(*)
      integer(c_size_t), value :: ne, ng
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_l1(e, ne, g, ng, out, d) bind(c, name="rm_verify_rel_l1_error") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t
      real(c_double), intent(in) :: e(*), g(*)
      integer(c_size_t), value :: ne, ng
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_max(e, ne, g, ng, out, d) bind(c, name="rm_verify_rel_max_error") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t
      real(c_double), intent(in) :: e(*), g(*)
      integer(c_size_t), value :: ne, ng
      real(c_double), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_abs(e, ne, g, ng, out, d) bind(c, name="rm_verify_max_abs_error") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t, max_t
      real(c_double), intent(in) :: e(*), g(*)
      integer(c_size_t), value :: ne, ng
      type(max_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_ulp_error(e, ne, g, ng, out, d) bind(c, name="rm_verify_max_ulp_error") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t, max_t
      real(c_double), intent(in) :: e(*), g(*)
      integer(c_size_t), value :: ne, ng
      type(max_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_growth_fit(s, ns, e, ne, out, d) bind(c, name="rm_verify_growth_fit") result(r)
      import :: c_double, c_int32_t, c_size_t, detail_t, growth_t
      real(c_double), intent(in) :: s(*), e(*)
      integer(c_size_t), value :: ns, ne
      type(growth_t), intent(out) :: out
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_version() bind(c, name="rm_verify_version") result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function
    function c_abs_error_f32(e, g, o, d) &
        bind(c, name="rm_verify_abs_error_f32") result(r)
      import
      real(c_float), value :: e, g
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_error_f32(e, g, o, d) &
        bind(c, name="rm_verify_rel_error_f32") result(r)
      import
      real(c_float), value :: e, g
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_min_abs_f32(e, g, o, d) &
        bind(c, name="rm_verify_min_abs_f32") result(r)
      import
      real(c_float), value :: e, g
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_min_rel_f32(e, g, o, d) &
        bind(c, name="rm_verify_min_rel_f32") result(r)
      import
      real(c_float), value :: e, g
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_size_f32(x, o, d) &
        bind(c, name="rm_verify_ulp_size_f32") result(r)
      import
      real(c_float), value :: x
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_error_f32(o0, g, o, d) &
        bind(c, name="rm_verify_ulp_error_f32") result(r)
      import
      real(c_double), value :: o0
      real(c_float), value :: g
      real(c_double), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_signed_ulp_error_f32(o0, g, o, d) &
        bind(c, name="rm_verify_signed_ulp_error_f32") result(r)
      import
      real(c_double), value :: o0
      real(c_float), value :: g
      real(c_double), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_class_f32(x, o, d) &
        bind(c, name="rm_verify_class_f32") result(r)
      import
      real(c_float), value :: x
      integer(c_int32_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_class_match_f32(e, g, o, d) &
        bind(c, name="rm_verify_class_match_f32") result(r)
      import
      real(c_float), value :: e, g
      integer(c_int32_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_ulp_distance_f32(a, b, o, p, d) &
        bind(c, name="rm_verify_ulp_distance_f32") result(r)
      import
      real(c_float), value :: a, b
      integer(c_int64_t), intent(out) :: o
      integer(c_int32_t), intent(out) :: p
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_parse_f32(t, n, o, d) &
        bind(c, name="rm_verify_parse_f32") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_check_f32(tol, e, g, o, d) &
        bind(c, name="rm_verify_check_f32") result(r)
      import
      type(rm_tolerance_f32), intent(in) :: tol
      real(c_float), value :: e, g
      integer(c_int32_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_first_passing_f32(t, n, e, g, o, d) &
        bind(c, name="rm_verify_first_passing_f32") result(r)
      import
      type(rm_tolerance_f32), intent(in) :: t(*)
      integer(c_size_t), value :: n
      real(c_float), value :: e, g
      type(tier_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_growth_f32(s, ns, e, ne, o, d) &
        bind(c, name="rm_verify_growth_fit_f32") result(r)
      import
      real(c_float), intent(in) :: s(*), e(*)
      integer(c_size_t), value :: ns, ne
      type(growth_f32_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_l2_norm_f32(x, n, o, d) &
        bind(c, name="rm_verify_l2_norm_f32") result(r)
      import
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_l1_norm_f32(x, n, o, d) &
        bind(c, name="rm_verify_l1_norm_f32") result(r)
      import
      real(c_float), intent(in) :: x(*)
      integer(c_size_t), value :: n
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_l2_error_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_rel_l2_error_f32") result(r)
      import
      real(c_float), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_l1_error_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_rel_l1_error_f32") result(r)
      import
      real(c_float), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_rel_max_error_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_rel_max_error_f32") result(r)
      import
      real(c_float), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      real(c_float), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_abs_error_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_max_abs_error_f32") result(r)
      import
      real(c_float), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      type(max_f32_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_ulp_error_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_max_ulp_error_f32") result(r)
      import
      real(c_double), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      type(max_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_ulp_distance(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_max_ulp_distance") result(r)
      import
      real(c_double), intent(in) :: e(*)
      real(c_double), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      type(dist_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_max_ulp_distance_f32(e, ne, g, ng, o, d) &
        bind(c, name="rm_verify_max_ulp_distance_f32") result(r)
      import
      real(c_float), intent(in) :: e(*)
      real(c_float), intent(in) :: g(*)
      integer(c_size_t), value :: ne, ng
      type(dist_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_expect(t, n, o, d) &
        bind(c, name="rm_verify_parse_expect") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(expect_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_list(t, n, sep, b, cap, o, d) &
        bind(c, name="rm_verify_list") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n, cap
      integer(c_int32_t), value :: sep
      type(text_t), intent(inout) :: b(*)
      integer(c_size_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_repr(w, ctx, x, o, d) &
        bind(c, name="rm_verify_write_repr_f64") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      real(c_double), value :: x
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_x_bin(a, bins, x, o, d) &
        bind(c, name="rm_verify_x_bin") result(r)
      import
      type(rm_axis), intent(in) :: a
      integer(c_size_t), value :: bins
      real(c_double), value :: x
      type(xbin_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_error_bin(bins, ulps, present, o, d) &
        bind(c, name="rm_verify_error_bin") result(r)
      import
      integer(c_size_t), value :: bins
      integer(c_int64_t), value :: ulps
      integer(c_int32_t), value :: present
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_merge_histograms(a, c, n, f, fc, fn, o, d) &
        bind(c, name="rm_verify_merge_histograms") result(r)
      import
      type(rm_axis), intent(in) :: a, f
      type(rm_hist_case), intent(in) :: c(*), fc(*)
      integer(c_size_t), value :: n, fn
      integer(c_int64_t), intent(out) :: o(*)
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_histogram_total(a, c, n, o, d) &
        bind(c, name="rm_verify_histogram_total") result(r)
      import
      type(rm_axis), intent(in) :: a
      type(rm_hist_case), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_error_quantile(a, c, n, num, den, o, d) &
        bind(c, name="rm_verify_error_quantile") result(r)
      import
      type(rm_axis), intent(in) :: a
      type(rm_hist_case), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), value :: num, den
      type(tier_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_merge_histograms_f32(a, c, n, f, fc, fn, o, d) &
        bind(c, name="rm_verify_merge_histograms_f32") result(r)
      import
      type(rm_axis), intent(in) :: a, f
      type(rm_hist_case), intent(in) :: c(*), fc(*)
      integer(c_size_t), value :: n, fn
      integer(c_int64_t), intent(out) :: o(*)
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_histogram_total_f32(a, c, n, o, d) &
        bind(c, name="rm_verify_histogram_total_f32") result(r)
      import
      type(rm_axis), intent(in) :: a
      type(rm_hist_case), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_error_quantile_f32(a, c, n, num, den, o, d) &
        bind(c, name="rm_verify_error_quantile_f32") result(r)
      import
      type(rm_axis), intent(in) :: a
      type(rm_hist_case), intent(in) :: c(*)
      integer(c_size_t), value :: n
      integer(c_int64_t), value :: num, den
      type(tier_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_table(t, n, o, d) &
        bind(c, name="rm_verify_parse_table") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(table_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_read(t, n, b, cap, o, d) &
        bind(c, name="rm_verify_read_file") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n, cap
      character(kind=c_char), intent(inout) :: b(*)
      integer(c_size_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_summary(w, ctx, s, o, d) &
        bind(c, name="rm_verify_write_summary") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      type(score_t), intent(in) :: s
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_markdown(w, ctx, t, n, s, o, d) &
        bind(c, name="rm_verify_write_markdown") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(score_t), intent(in) :: s
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_expect_f32(t, n, o, d) &
        bind(c, name="rm_verify_parse_expect_f32") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(expect_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_list_f32(t, n, sep, b, cap, o, d) &
        bind(c, name="rm_verify_list_f32") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n, cap
      integer(c_int32_t), value :: sep
      type(text_t), intent(inout) :: b(*)
      integer(c_size_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_repr_f32(w, ctx, x, o, d) &
        bind(c, name="rm_verify_write_repr_f32") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      real(c_float), value :: x
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_x_bin_f32(a, bins, x, o, d) &
        bind(c, name="rm_verify_x_bin_f32") result(r)
      import
      type(rm_axis), intent(in) :: a
      integer(c_size_t), value :: bins
      real(c_double), value :: x
      type(xbin_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_error_bin_f32(bins, ulps, present, o, d) &
        bind(c, name="rm_verify_error_bin_f32") result(r)
      import
      integer(c_size_t), value :: bins
      integer(c_int64_t), value :: ulps
      integer(c_int32_t), value :: present
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_table_f32(t, n, o, d) &
        bind(c, name="rm_verify_parse_table_f32") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(table_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_read_f32(t, n, b, cap, o, d) &
        bind(c, name="rm_verify_read_file_f32") result(r)
      import
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n, cap
      character(kind=c_char), intent(inout) :: b(*)
      integer(c_size_t), intent(inout) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_summary_f32(w, ctx, s, o, d) &
        bind(c, name="rm_verify_write_summary_f32") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      type(score_t_f32), intent(in) :: s
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_markdown_f32(w, ctx, t, n, s, o, d) &
        bind(c, name="rm_verify_write_markdown_f32") result(r)
      import
      type(c_funptr), value :: w
      type(c_ptr), value :: ctx
      character(kind=c_char), intent(in) :: t(*)
      integer(c_size_t), value :: n
      type(score_t_f32), intent(in) :: s
      integer(c_size_t), intent(out) :: o
      type(detail_t), intent(inout) :: d
      integer(c_int32_t) :: r
    end function
    function c_error_kind(code) &
        bind(c, name="rm_verify_error_kind") result(r)
      import
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: r
    end function
    function c_kind_name(code) &
        bind(c, name="rm_verify_error_kind_name") result(r)
      import
      integer(c_int32_t), value :: code
      type(c_ptr) :: r
    end function
  end interface

  public :: rm_class, rm_class_match, rm_abs_error, rm_rel_error, rm_ulp_distance, rm_ulp_size
  public :: rm_ulp_error, rm_signed_ulp_error, rm_parse_f64, rm_check, rm_first_passing
  public :: rm_min_abs, rm_min_rel, rm_l2_norm, rm_l1_norm, rm_rel_l2_error, rm_rel_l1_error
  public :: rm_rel_max_error, rm_max_abs_error, rm_max_ulp_error, rm_growth_fit, rm_version
  public :: rm_error_message
  public :: rm_abs_error_f32
  public :: rm_rel_error_f32
  public :: rm_min_abs_f32
  public :: rm_min_rel_f32
  public :: rm_ulp_size_f32
  public :: rm_ulp_error_f32
  public :: rm_signed_ulp_error_f32
  public :: rm_class_f32
  public :: rm_class_match_f32
  public :: rm_ulp_distance_f32
  public :: rm_parse_f32
  public :: rm_check_f32
  public :: rm_first_passing_f32
  public :: rm_growth_fit_f32
  public :: rm_l2_norm_f32
  public :: rm_l1_norm_f32
  public :: rm_rel_l2_error_f32
  public :: rm_rel_l1_error_f32
  public :: rm_rel_max_error_f32
  public :: rm_max_abs_error_f32
  public :: rm_max_ulp_error_f32
  public :: rm_max_ulp_distance
  public :: rm_max_ulp_distance_f32
  public :: rm_parse_expect
  public :: rm_list
  public :: rm_write_repr_f64
  public :: rm_x_bin
  public :: rm_error_bin
  public :: rm_merge_histograms, rm_histogram_total, rm_error_quantile
  public :: rm_merge_histograms_f32, rm_histogram_total_f32, rm_error_quantile_f32
  public :: rm_parse_table
  public :: rm_read_file
  public :: rm_write_summary
  public :: rm_write_markdown
  public :: rm_parse_expect_f32
  public :: rm_list_f32
  public :: rm_write_repr_f32
  public :: rm_x_bin_f32
  public :: rm_error_bin_f32
  public :: rm_parse_table_f32
  public :: rm_read_file_f32
  public :: rm_write_summary_f32
  public :: rm_write_markdown_f32
  public :: rm_error_kind
  public :: rm_error_kind_name

contains

  !> A short name of the error kind of a status code.
  function rm_error_message(status) result(text)
    integer, intent(in) :: status
    character(len=:), allocatable :: text
    select case (iand(status, 255))
    case (0); text = "ok"
    case (1); text = "invalid input"
    case (2); text = "no value"
    case (3); text = "format"
    case (4); text = "io"
    case (5); text = "null pointer"
    case (6); text = "panic"
    case default; text = "unknown error"
    end select
  end function

  !> Class tag 0 to 8 of x.
  function rm_class(x, tag) result(status)
    real(c_double), intent(in) :: x
    integer, intent(out) :: tag
    integer :: status
    type(detail_t) :: d
    integer(c_int32_t) :: o
    o = 0
    status = int(c_class(x, o, d)); tag = int(o)
  end function

  !> match is 1 when the classes of expected and got are equal, else 0.
  function rm_class_match(expected, got, match) result(status)
    real(c_double), intent(in) :: expected, got
    integer, intent(out) :: match
    integer :: status
    type(detail_t) :: d
    integer(c_int32_t) :: o
    o = 0
    status = int(c_class_match(expected, got, o, d)); match = int(o)
  end function

  !> Absolute error, in the units of the input.
  function rm_abs_error(expected, got, value) result(status)
    real(c_double), intent(in) :: expected, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_abs_error(expected, got, value, d))
  end function

  !> Relative error, without units.
  function rm_rel_error(expected, got, value) result(status)
    real(c_double), intent(in) :: expected, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_rel_error(expected, got, value, d))
  end function

  !> Distance in ULPs; present is .false. when there is no distance.
  function rm_ulp_distance(a, b, distance, present) result(status)
    real(c_double), intent(in) :: a, b
    integer(c_int64_t), intent(out) :: distance
    logical, intent(out) :: present
    integer :: status
    type(detail_t) :: d
    integer(c_int32_t) :: p
    distance = 0; p = 0
    status = int(c_ulp_distance(a, b, distance, p, d)); present = (p /= 0)
  end function

  !> Spacing of the floats at x, in the units of x.
  function rm_ulp_size(x, value) result(status)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_ulp_size(x, value, d))
  end function

  !> Absolute error in fractional ULPs against a double precision oracle.
  function rm_ulp_error(oracle, got, value) result(status)
    real(c_double), intent(in) :: oracle, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_ulp_error(oracle, got, value, d))
  end function

  !> Signed error in fractional ULPs.
  function rm_signed_ulp_error(oracle, got, value) result(status)
    real(c_double), intent(in) :: oracle, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_signed_ulp_error(oracle, got, value, d))
  end function

  !> Parses text with the number grammar of the library.
  function rm_parse_f64(text, value) result(status)
    character(len=*), intent(in) :: text
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    character(kind=c_char) :: buf(max(len(text), 1))
    integer :: i
    do i = 1, len(text)
      buf(i) = text(i:i)
    end do
    value = 0.0_c_double
    status = int(c_parse_f64(buf, int(len(text), c_size_t), value, d))
  end function

  !> passed is .true. when got is within the tolerance of expected.
  function rm_check(tol, expected, got, passed) result(status)
    type(rm_tolerance), intent(in) :: tol
    real(c_double), intent(in) :: expected, got
    logical, intent(out) :: passed
    integer :: status
    type(detail_t) :: d
    integer(c_int32_t) :: o
    o = 0
    status = int(c_check(tol, expected, got, o, d)); passed = (o /= 0)
  end function

  !> Zero-based index of the first passing tier; present is .false. when none passes.
  function rm_first_passing(tiers, expected, got, tier, present) result(status)
    type(rm_tolerance), intent(in) :: tiers(:)
    real(c_double), intent(in) :: expected, got
    integer, intent(out) :: tier
    logical, intent(out) :: present
    integer :: status
    type(detail_t) :: d
    type(tier_t) :: o
    o%value = 0; o%present = 0
    status = int(c_first_passing(tiers, int(size(tiers), c_size_t), expected, got, o, d))
    tier = int(o%value); present = (o%present /= 0)
  end function

  !> Smallest absolute bound that passes.
  function rm_min_abs(expected, got, value) result(status)
    real(c_double), intent(in) :: expected, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_min_abs(expected, got, value, d))
  end function

  !> Smallest relative bound that passes.
  function rm_min_rel(expected, got, value) result(status)
    real(c_double), intent(in) :: expected, got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_min_rel(expected, got, value, d))
  end function

  !> Euclidean norm of x.
  function rm_l2_norm(x, value) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_l2_norm(x, int(size(x), c_size_t), value, d))
  end function

  !> Sum of the absolute values of x.
  function rm_l1_norm(x, value) result(status)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_l1_norm(x, int(size(x), c_size_t), value, d))
  end function

  !> Relative error in the 2-norm.
  function rm_rel_l2_error(expected, got, value) result(status)
    real(c_double), intent(in) :: expected(:), got(:)
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_rel_l2(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), value, d))
  end function

  !> Relative error in the 1-norm.
  function rm_rel_l1_error(expected, got, value) result(status)
    real(c_double), intent(in) :: expected(:), got(:)
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_rel_l1(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), value, d))
  end function

  !> Largest relative error of the pairs.
  function rm_rel_max_error(expected, got, value) result(status)
    real(c_double), intent(in) :: expected(:), got(:)
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_rel_max(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), value, d))
  end function

  !> Largest absolute error and its one-based index.
  function rm_max_abs_error(expected, got, value, index) result(status)
    real(c_double), intent(in) :: expected(:), got(:)
    real(c_double), intent(out) :: value
    integer, intent(out) :: index
    integer :: status
    type(detail_t) :: d
    type(max_t) :: o
    o%value = 0.0_c_double; o%index = 0
    status = int(c_max_abs(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  !> Largest fractional ULP error and its one-based index.
  function rm_max_ulp_error(oracle, got, value, index) result(status)
    real(c_double), intent(in) :: oracle(:), got(:)
    real(c_double), intent(out) :: value
    integer, intent(out) :: index
    integer :: status
    type(detail_t) :: d
    type(max_t) :: o
    o%value = 0.0_c_double; o%index = 0
    status = int(c_max_ulp_error(oracle, int(size(oracle), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  !> Fit of log2 errors against log2 sizes.
  function rm_growth_fit(sizes, errors, exponent, intercept) result(status)
    real(c_double), intent(in) :: sizes(:), errors(:)
    real(c_double), intent(out) :: exponent, intercept
    integer :: status
    type(detail_t) :: d
    type(growth_t) :: o
    o%exponent = 0.0_c_double; o%intercept = 0.0_c_double
    status = int(c_growth_fit(sizes, int(size(sizes), c_size_t), errors, int(size(errors), c_size_t), o, d))
    exponent = o%exponent; intercept = o%intercept
  end function

  !> The version of the library.
  function rm_version() result(text)
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    integer :: n, i
    call c_f_pointer(c_version(), p, [256])
    n = 0
    do while (n < 256)
      if (p(n + 1) == c_null_char) exit
      n = n + 1
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = p(i)
    end do
  end function

  !> Text as an array of C characters.
  function to_c(text) result(buf)
    character(len=*), intent(in) :: text
    character(kind=c_char) :: buf(max(len(text), 1))
    integer :: i
    buf = c_null_char
    do i = 1, len(text)
      buf(i) = text(i:i)
    end do
  end function

  !> Text of n bytes at data.
  function from_c(data, n) result(text)
    type(c_ptr), intent(in) :: data
    integer(c_size_t), intent(in) :: n
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    integer :: i
    allocate (character(len=int(n)) :: text)
    if (n == 0) return
    call c_f_pointer(data, p, [int(n)])
    do i = 1, int(n)
      text(i:i) = p(i)
    end do
  end function

  !> Writer callback of the C library: appends the bytes to the sink.
  function collect(ctx, bytes, n) bind(c) result(r)
    type(c_ptr), value :: ctx, bytes
    integer(c_size_t), value :: n
    integer(c_int32_t) :: r
    type(sink_t), pointer :: sink
    call c_f_pointer(ctx, sink)
    sink%text = sink%text // from_c(bytes, n)
    r = 0
  end function

  function rm_abs_error_f32(e, g, value) result(status)
    real(c_float), intent(in) :: e, g
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_abs_error_f32(e, g, value, d))
  end function

  function rm_rel_error_f32(e, g, value) result(status)
    real(c_float), intent(in) :: e, g
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_rel_error_f32(e, g, value, d))
  end function

  function rm_min_abs_f32(e, g, value) result(status)
    real(c_float), intent(in) :: e, g
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_min_abs_f32(e, g, value, d))
  end function

  function rm_min_rel_f32(e, g, value) result(status)
    real(c_float), intent(in) :: e, g
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_min_rel_f32(e, g, value, d))
  end function

  function rm_ulp_size_f32(x, value) result(status)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_ulp_size_f32(x, value, d))
  end function

  function rm_ulp_error_f32(oracle, got, value) result(status)
    real(c_double), intent(in) :: oracle
    real(c_float), intent(in) :: got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_ulp_error_f32(oracle, got, value, d))
  end function

  function rm_signed_ulp_error_f32(oracle, got, value) result(status)
    real(c_double), intent(in) :: oracle
    real(c_float), intent(in) :: got
    real(c_double), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_double
    status = int(c_signed_ulp_error_f32(oracle, got, value, d))
  end function

  function rm_class_f32(x, tag) result(status)
    real(c_float), intent(in) :: x
    integer, intent(out) :: tag
    integer(c_int32_t) :: o
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_class_f32(x, o, d)); tag = int(o)
  end function

  function rm_class_match_f32(expected, got, match) result(status)
    real(c_float), intent(in) :: expected, got
    integer, intent(out) :: match
    integer(c_int32_t) :: o
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_class_match_f32(expected, got, o, d)); match = int(o)
  end function

  function rm_ulp_distance_f32(a, b, distance, present) result(status)
    real(c_float), intent(in) :: a, b
    integer(c_int64_t), intent(out) :: distance
    logical, intent(out) :: present
    integer(c_int32_t) :: p
    integer :: status
    type(detail_t) :: d
    distance = 0; p = 0
    status = int(c_ulp_distance_f32(a, b, distance, p, d)); present = (p /= 0)
  end function

  function rm_parse_f32(text, value) result(status)
    character(len=*), intent(in) :: text
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_parse_f32(to_c(text), int(len(text), c_size_t), value, d))
  end function

  function rm_check_f32(tol, expected, got, passed) result(status)
    type(rm_tolerance_f32), intent(in) :: tol
    real(c_float), intent(in) :: expected, got
    logical, intent(out) :: passed
    integer(c_int32_t) :: o
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_check_f32(tol, expected, got, o, d)); passed = (o /= 0)
  end function

  function rm_first_passing_f32(tiers, expected, got, tier, present) result(status)
    type(rm_tolerance_f32), intent(in) :: tiers(:)
    real(c_float), intent(in) :: expected, got
    integer, intent(out) :: tier
    logical, intent(out) :: present
    type(tier_t) :: o
    integer :: status
    type(detail_t) :: d
    o%value = 0; o%present = 0
    status = int(c_first_passing_f32(tiers, int(size(tiers), c_size_t), expected, got, o, d))
    tier = int(o%value); present = (o%present /= 0)
  end function

  function rm_growth_fit_f32(sizes, errors, exponent, intercept) result(status)
    real(c_float), intent(in) :: sizes(:), errors(:)
    real(c_float), intent(out) :: exponent, intercept
    type(growth_f32_t) :: o
    integer :: status
    type(detail_t) :: d
    o%exponent = 0.0_c_float; o%intercept = 0.0_c_float
    status = int(c_growth_f32(sizes, int(size(sizes), c_size_t), errors, int(size(errors), c_size_t), o, d))
    exponent = o%exponent; intercept = o%intercept
  end function

  function rm_l2_norm_f32(x, value) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_l2_norm_f32(x, int(size(x), c_size_t), value, d))
  end function

  function rm_l1_norm_f32(x, value) result(status)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(out) :: value
    integer :: status
    type(detail_t) :: d
    value = 0.0_c_float
    status = int(c_l1_norm_f32(x, int(size(x), c_size_t), value, d))
  end function

  function rm_rel_l2_error_f32(expected, got, value) result(status)
    real(c_float), intent(in) :: expected(:), got(:)
    real(c_float), intent(out) :: value
    real(c_float) :: o
    integer :: status
    type(detail_t) :: d
    o = 0.0_c_float
    status = int(c_rel_l2_error_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d)); value = o
  end function

  function rm_rel_l1_error_f32(expected, got, value) result(status)
    real(c_float), intent(in) :: expected(:), got(:)
    real(c_float), intent(out) :: value
    real(c_float) :: o
    integer :: status
    type(detail_t) :: d
    o = 0.0_c_float
    status = int(c_rel_l1_error_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d)); value = o
  end function

  function rm_rel_max_error_f32(expected, got, value) result(status)
    real(c_float), intent(in) :: expected(:), got(:)
    real(c_float), intent(out) :: value
    real(c_float) :: o
    integer :: status
    type(detail_t) :: d
    o = 0.0_c_float
    status = int(c_rel_max_error_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d)); value = o
  end function

  function rm_max_abs_error_f32(expected, got, value, index) result(status)
    real(c_float), intent(in) :: expected(:)
    real(c_float), intent(in) :: got(:)
    real(c_float), intent(out) :: value
    integer, intent(out) :: index
    type(max_f32_t) :: o
    integer :: status
    type(detail_t) :: d
    o%value = 0; o%index = 0
    status = int(c_max_abs_error_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  function rm_max_ulp_error_f32(expected, got, value, index) result(status)
    real(c_double), intent(in) :: expected(:)
    real(c_float), intent(in) :: got(:)
    real(c_double), intent(out) :: value
    integer, intent(out) :: index
    type(max_t) :: o
    integer :: status
    type(detail_t) :: d
    o%value = 0; o%index = 0
    status = int(c_max_ulp_error_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  function rm_max_ulp_distance(expected, got, value, index) result(status)
    real(c_double), intent(in) :: expected(:)
    real(c_double), intent(in) :: got(:)
    integer(c_int64_t), intent(out) :: value
    integer, intent(out) :: index
    type(dist_t) :: o
    integer :: status
    type(detail_t) :: d
    o%value = 0; o%index = 0
    status = int(c_max_ulp_distance(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  function rm_max_ulp_distance_f32(expected, got, value, index) result(status)
    real(c_float), intent(in) :: expected(:)
    real(c_float), intent(in) :: got(:)
    integer(c_int64_t), intent(out) :: value
    integer, intent(out) :: index
    type(dist_t) :: o
    integer :: status
    type(detail_t) :: d
    o%value = 0; o%index = 0
    status = int(c_max_ulp_distance_f32(expected, int(size(expected), c_size_t), got, int(size(got), c_size_t), o, d))
    value = o%value; index = int(o%index) + 1
  end function

  function rm_parse_expect(text, kind, name, line) result(status)
    character(len=*), intent(in) :: text
    integer, intent(out) :: kind, line
    character(len=*), intent(out) :: name
    character(kind=c_char), target :: buf(max(len(text), 1))
    type(expect_t) :: o
    integer :: status
    type(detail_t) :: d
    buf = to_c(text)
    o%kind = 0; o%data = c_null_ptr; o%len = 0; o%line = 0
    status = int(c_expect(buf, int(len(text), c_size_t), o, d))
    kind = int(o%kind); line = int(o%line); name = from_c(o%data, o%len)
  end function

  function rm_list(text, separator, items, count) result(status)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: separator
    character(len=*), intent(inout) :: items(:)
    integer, intent(out) :: count
    character(kind=c_char), target :: buf(max(len(text), 1))
    type(text_t) :: b(max(size(items), 1))
    integer(c_size_t) :: o
    integer :: i
    integer :: status
    type(detail_t) :: d
    buf = to_c(text); o = 0
    status = int(c_list(buf, int(len(text), c_size_t), int(iachar(separator), c_int32_t), b, int(size(items), c_size_t), o, d))
    count = int(o)
    if (status /= 0) return
    do i = 1, count
      items(i) = from_c(b(i)%data, b(i)%len)
    end do
  end function

  function rm_write_repr_f64(x, text) result(status)
    real(c_double), intent(in) :: x
    character(len=:), allocatable, intent(out) :: text
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    sink%text = ''
    status = int(c_repr(c_funloc(collect), c_loc(sink), x, o, d))
    text = sink%text
  end function

  function rm_x_bin(axis, bins, x, kind, index) result(status)
    type(rm_axis), intent(in) :: axis
    integer, intent(in) :: bins
    real(c_double), intent(in) :: x
    integer, intent(out) :: kind, index
    type(xbin_t) :: o
    integer :: status
    type(detail_t) :: d
    o%kind = 0; o%index = 0
    status = int(c_x_bin(axis, int(bins, c_size_t), x, o, d))
    kind = int(o%kind); index = int(o%index)
  end function

  function rm_error_bin(bins, ulps, present, bin) result(status)
    integer, intent(in) :: bins
    integer(c_int64_t), intent(in) :: ulps
    logical, intent(in) :: present
    integer, intent(out) :: bin
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_error_bin(int(bins, c_size_t), ulps, merge(1_c_int32_t, 0_c_int32_t, present), o, d))
    bin = int(o)
  end function

  !> Merges two 4 by 8 histograms built from case lists. counts has 35 values: 32 cells row by row, then under, over, NaN.
  function rm_merge_histograms(axis, cases, from, from_cases, counts) result(status)
    type(rm_axis), intent(in) :: axis, from
    type(rm_hist_case), intent(in) :: cases(:), from_cases(:)
    integer(c_int64_t), intent(out) :: counts(35)
    type(rm_hist_case), allocatable :: a(:), b(:)
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))), b(max(1, size(from_cases))))
    a(1:size(cases)) = cases
    b(1:size(from_cases)) = from_cases
    counts = 0
    status = int(c_merge_histograms(axis, a, int(size(cases), c_size_t), from, b, &
                 int(size(from_cases), c_size_t), counts, d))
  end function

  !> The saturating total of all counts of a 4 by 8 histogram built from a case list.
  function rm_histogram_total(axis, cases, total) result(status)
    type(rm_axis), intent(in) :: axis
    type(rm_hist_case), intent(in) :: cases(:)
    integer(c_int64_t), intent(out) :: total
    type(rm_hist_case), allocatable :: a(:)
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))))
    a(1:size(cases)) = cases
    total = 0
    status = int(c_histogram_total(axis, a, int(size(cases), c_size_t), total, d))
  end function

  !> The first error bin at rank max(1, ceil(num * n / den)). present is .false. when there is none.
  function rm_error_quantile(axis, cases, num, den, bin, present) result(status)
    type(rm_axis), intent(in) :: axis
    type(rm_hist_case), intent(in) :: cases(:)
    integer(c_int64_t), intent(in) :: num, den
    integer, intent(out) :: bin
    logical, intent(out) :: present
    type(rm_hist_case), allocatable :: a(:)
    type(tier_t) :: o
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))))
    a(1:size(cases)) = cases
    o%value = 0; o%present = 0
    status = int(c_error_quantile(axis, a, int(size(cases), c_size_t), num, den, o, d))
    bin = int(o%value); present = (o%present /= 0)
  end function

  !> Merges two 4 by 8 histograms built from case lists. counts has 35 values: 32 cells row by row, then under, over, NaN.
  function rm_merge_histograms_f32(axis, cases, from, from_cases, counts) result(status)
    type(rm_axis), intent(in) :: axis, from
    type(rm_hist_case), intent(in) :: cases(:), from_cases(:)
    integer(c_int64_t), intent(out) :: counts(35)
    type(rm_hist_case), allocatable :: a(:), b(:)
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))), b(max(1, size(from_cases))))
    a(1:size(cases)) = cases
    b(1:size(from_cases)) = from_cases
    counts = 0
    status = int(c_merge_histograms_f32(axis, a, int(size(cases), c_size_t), from, b, &
                 int(size(from_cases), c_size_t), counts, d))
  end function

  !> The saturating total of all counts of a 4 by 8 histogram built from a case list.
  function rm_histogram_total_f32(axis, cases, total) result(status)
    type(rm_axis), intent(in) :: axis
    type(rm_hist_case), intent(in) :: cases(:)
    integer(c_int64_t), intent(out) :: total
    type(rm_hist_case), allocatable :: a(:)
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))))
    a(1:size(cases)) = cases
    total = 0
    status = int(c_histogram_total_f32(axis, a, int(size(cases), c_size_t), total, d))
  end function

  !> The first error bin at rank max(1, ceil(num * n / den)). present is .false. when there is none.
  function rm_error_quantile_f32(axis, cases, num, den, bin, present) result(status)
    type(rm_axis), intent(in) :: axis
    type(rm_hist_case), intent(in) :: cases(:)
    integer(c_int64_t), intent(in) :: num, den
    integer, intent(out) :: bin
    logical, intent(out) :: present
    type(rm_hist_case), allocatable :: a(:)
    type(tier_t) :: o
    integer :: status
    type(detail_t) :: d
    allocate(a(max(1, size(cases))))
    a(1:size(cases)) = cases
    o%value = 0; o%present = 0
    status = int(c_error_quantile_f32(axis, a, int(size(cases), c_size_t), num, den, o, d))
    bin = int(o%value); present = (o%present /= 0)
  end function

  function rm_parse_table(text, columns, header, records) result(status)
    character(len=*), intent(in) :: text
    integer, intent(out) :: columns, header, records
    type(table_t) :: o
    integer :: status
    type(detail_t) :: d
    o%columns = 0; o%header = 0; o%records = 0
    status = int(c_table(to_c(text), int(len(text), c_size_t), o, d))
    columns = int(o%columns); header = int(o%header); records = int(o%records)
  end function

  function rm_read_file(path, buffer, length) result(status)
    character(len=*), intent(in) :: path
    character(len=*), intent(inout) :: buffer
    integer, intent(out) :: length
    character(kind=c_char) :: b(max(len(buffer), 1))
    integer(c_size_t) :: o
    integer :: i
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_read(to_c(path), int(len(path), c_size_t), b, int(len(buffer), c_size_t), o, d))
    length = int(o)
    if (status /= 0) return
    buffer = ''
    do i = 1, length
      buffer(i:i) = b(i)
    end do
  end function

  function rm_write_summary(tiers, axis, cases, text) result(status)
    type(rm_tolerance), intent(in) :: tiers(3)
    type(rm_axis), intent(in) :: axis
    type(rm_case), intent(in) :: cases(:)
    character(len=:), allocatable, intent(out) :: text
    type(rm_case), target :: held(max(size(cases), 1))
    type(score_t) :: s
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    held(1:size(cases)) = cases
    s%tiers = tiers; s%axis = axis%kind; s%lo = axis%lo; s%hi = axis%hi
    s%cases = c_loc(held); s%len = int(size(cases), c_size_t)
    sink%text = ''
    status = int(c_summary(c_funloc(collect), c_loc(sink), s, o, d))
    text = sink%text
  end function

  function rm_write_markdown(title, tiers, axis, cases, text) result(status)
    character(len=*), intent(in) :: title
    type(rm_tolerance), intent(in) :: tiers(3)
    type(rm_axis), intent(in) :: axis
    type(rm_case), intent(in) :: cases(:)
    character(len=:), allocatable, intent(out) :: text
    type(rm_case), target :: held(max(size(cases), 1))
    type(score_t) :: s
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    held(1:size(cases)) = cases
    s%tiers = tiers; s%axis = axis%kind; s%lo = axis%lo; s%hi = axis%hi
    s%cases = c_loc(held); s%len = int(size(cases), c_size_t)
    sink%text = ''
    status = int(c_markdown(c_funloc(collect), c_loc(sink), to_c(title), int(len(title), c_size_t), s, o, d))
    text = sink%text
  end function

  function rm_parse_expect_f32(text, kind, name, line) result(status)
    character(len=*), intent(in) :: text
    integer, intent(out) :: kind, line
    character(len=*), intent(out) :: name
    character(kind=c_char), target :: buf(max(len(text), 1))
    type(expect_t) :: o
    integer :: status
    type(detail_t) :: d
    buf = to_c(text)
    o%kind = 0; o%data = c_null_ptr; o%len = 0; o%line = 0
    status = int(c_expect_f32(buf, int(len(text), c_size_t), o, d))
    kind = int(o%kind); line = int(o%line); name = from_c(o%data, o%len)
  end function

  function rm_list_f32(text, separator, items, count) result(status)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: separator
    character(len=*), intent(inout) :: items(:)
    integer, intent(out) :: count
    character(kind=c_char), target :: buf(max(len(text), 1))
    type(text_t) :: b(max(size(items), 1))
    integer(c_size_t) :: o
    integer :: i
    integer :: status
    type(detail_t) :: d
    buf = to_c(text); o = 0
    status = int(c_list_f32(buf, int(len(text), c_size_t), int(iachar(separator), c_int32_t), b, int(size(items), c_size_t), o, d))
    count = int(o)
    if (status /= 0) return
    do i = 1, count
      items(i) = from_c(b(i)%data, b(i)%len)
    end do
  end function

  function rm_write_repr_f32(x, text) result(status)
    real(c_float), intent(in) :: x
    character(len=:), allocatable, intent(out) :: text
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    sink%text = ''
    status = int(c_repr_f32(c_funloc(collect), c_loc(sink), x, o, d))
    text = sink%text
  end function

  function rm_x_bin_f32(axis, bins, x, kind, index) result(status)
    type(rm_axis), intent(in) :: axis
    integer, intent(in) :: bins
    real(c_double), intent(in) :: x
    integer, intent(out) :: kind, index
    type(xbin_t) :: o
    integer :: status
    type(detail_t) :: d
    o%kind = 0; o%index = 0
    status = int(c_x_bin_f32(axis, int(bins, c_size_t), x, o, d))
    kind = int(o%kind); index = int(o%index)
  end function

  function rm_error_bin_f32(bins, ulps, present, bin) result(status)
    integer, intent(in) :: bins
    integer(c_int64_t), intent(in) :: ulps
    logical, intent(in) :: present
    integer, intent(out) :: bin
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_error_bin_f32(int(bins, c_size_t), ulps, merge(1_c_int32_t, 0_c_int32_t, present), o, d))
    bin = int(o)
  end function

  function rm_parse_table_f32(text, columns, header, records) result(status)
    character(len=*), intent(in) :: text
    integer, intent(out) :: columns, header, records
    type(table_t) :: o
    integer :: status
    type(detail_t) :: d
    o%columns = 0; o%header = 0; o%records = 0
    status = int(c_table_f32(to_c(text), int(len(text), c_size_t), o, d))
    columns = int(o%columns); header = int(o%header); records = int(o%records)
  end function

  function rm_read_file_f32(path, buffer, length) result(status)
    character(len=*), intent(in) :: path
    character(len=*), intent(inout) :: buffer
    integer, intent(out) :: length
    character(kind=c_char) :: b(max(len(buffer), 1))
    integer(c_size_t) :: o
    integer :: i
    integer :: status
    type(detail_t) :: d
    o = 0
    status = int(c_read_f32(to_c(path), int(len(path), c_size_t), b, int(len(buffer), c_size_t), o, d))
    length = int(o)
    if (status /= 0) return
    buffer = ''
    do i = 1, length
      buffer(i:i) = b(i)
    end do
  end function

  function rm_write_summary_f32(tiers, axis, cases, text) result(status)
    type(rm_tolerance_f32), intent(in) :: tiers(3)
    type(rm_axis), intent(in) :: axis
    type(rm_case_f32), intent(in) :: cases(:)
    character(len=:), allocatable, intent(out) :: text
    type(rm_case_f32), target :: held(max(size(cases), 1))
    type(score_t_f32) :: s
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    held(1:size(cases)) = cases
    s%tiers = tiers; s%axis = axis%kind; s%lo = axis%lo; s%hi = axis%hi
    s%cases = c_loc(held); s%len = int(size(cases), c_size_t)
    sink%text = ''
    status = int(c_summary_f32(c_funloc(collect), c_loc(sink), s, o, d))
    text = sink%text
  end function

  function rm_write_markdown_f32(title, tiers, axis, cases, text) result(status)
    character(len=*), intent(in) :: title
    type(rm_tolerance_f32), intent(in) :: tiers(3)
    type(rm_axis), intent(in) :: axis
    type(rm_case_f32), intent(in) :: cases(:)
    character(len=:), allocatable, intent(out) :: text
    type(rm_case_f32), target :: held(max(size(cases), 1))
    type(score_t_f32) :: s
    type(sink_t), target :: sink
    integer(c_size_t) :: o
    integer :: status
    type(detail_t) :: d
    held(1:size(cases)) = cases
    s%tiers = tiers; s%axis = axis%kind; s%lo = axis%lo; s%hi = axis%hi
    s%cases = c_loc(held); s%len = int(size(cases), c_size_t)
    sink%text = ''
    status = int(c_markdown_f32(c_funloc(collect), c_loc(sink), to_c(title), int(len(title), c_size_t), s, o, d))
    text = sink%text
  end function

  !> The kind (low 8 bits) of a status code.
  function rm_error_kind(code) result(kind)
    integer, intent(in) :: code
    integer :: kind
    kind = int(c_error_kind(int(code, c_int32_t)))
  end function

  !> The name of the kind of a status code, as the C library writes it.
  function rm_error_kind_name(code) result(text)
    integer, intent(in) :: code
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: p(:)
    integer :: n
    call c_f_pointer(c_kind_name(int(code, c_int32_t)), p, [64])
    n = 0
    do while (p(n + 1) /= c_null_char)
      n = n + 1
    end do
    text = from_c(c_loc(p(1)), int(n, c_size_t))
  end function

end module ricemath_verify
