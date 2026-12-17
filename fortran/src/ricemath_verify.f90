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
  end interface

  public :: rm_class, rm_class_match, rm_abs_error, rm_rel_error, rm_ulp_distance, rm_ulp_size
  public :: rm_ulp_error, rm_signed_ulp_error, rm_parse_f64, rm_check, rm_first_passing
  public :: rm_min_abs, rm_min_rel, rm_l2_norm, rm_l1_norm, rm_rel_l2_error, rm_rel_l1_error
  public :: rm_rel_max_error, rm_max_abs_error, rm_max_ulp_error, rm_growth_fit, rm_version
  public :: rm_error_message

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

end module ricemath_verify
