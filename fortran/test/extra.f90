!> Single precision, text, table, file and report functions of the Fortran binding.
!> The expected numbers are exact results, so they are compared without a tolerance.
program extra
  use, intrinsic :: iso_c_binding
  use ricemath_verify
  implicit none

  integer :: failures = 0

  call single()
  call text_and_tables()
  call reports()

  print '(a,i0,a)', "extra: ", failures, " failures"
  if (failures > 0) stop 1

contains

  subroutine expect(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (ok) return
    failures = failures + 1
    print '(a)', "FAIL: " // what
  end subroutine

  subroutine single()
    real(c_float) :: v, w, one, x(2), y(2), nan
    real(c_double) :: u, e(2)
    integer(c_int64_t) :: ulps
    type(rm_tolerance_f32) :: tol(2)
    integer :: n, m, i
    logical :: flag
    one = 1.0_c_float
    nan = transfer(int(z"7FC00000", c_int32_t), one)
    x = [3.0_c_float, 4.0_c_float]
    y = [3.0_c_float, 5.0_c_float]
    e = [3.0_c_double, 4.0_c_double]

    call expect(rm_abs_error_f32(one, 1.25_c_float, v) == 0 .and. v == 0.25_c_float, "abs_error_f32")
    call expect(rm_rel_error_f32(one, 1.25_c_float, v) == 0 .and. v == 0.25_c_float, "rel_error_f32")
    call expect(rm_min_abs_f32(one, 1.25_c_float, v) == 0 .and. v == 0.25_c_float, "min_abs_f32")
    call expect(rm_min_rel_f32(one, 1.25_c_float, v) == 0 .and. v == 0.25_c_float, "min_rel_f32")
    call expect(rm_ulp_size_f32(one, v) == 0 .and. v == epsilon(one), "ulp_size_f32")
    call expect(rm_class_f32(one, n) == 0, "class_f32")
    call expect(rm_class(1.0_c_double, m) == 0 .and. n == m, "class_f32 tag")
    call expect(rm_class_match_f32(one, one, n) == 0 .and. n == 1, "class_match_f32")
    call expect(rm_ulp_distance_f32(one, one + epsilon(one), ulps, flag) == 0 .and. flag .and. ulps == 1, "ulp_distance_f32")
    call expect(rm_parse_f32("1.5", v) == 0 .and. v == 1.5_c_float, "parse_f32")
    call expect(rm_ulp_error_f32(1.0_c_double, one, u) == 0 .and. u == 0.0_c_double, "ulp_error_f32")
    call expect(rm_signed_ulp_error_f32(1.0_c_double, one, u) == 0 .and. u == 0.0_c_double, "signed_ulp_error_f32")
    tol(1) = rm_tolerance_f32(RM_ULPS, 0.0_c_float, 0.0_c_float, 0_c_int64_t)
    tol(2) = rm_tolerance_f32(RM_ABS_REL, 0.5_c_float, 0.0_c_float, 0_c_int64_t)
    call expect(rm_check_f32(tol(2), one, 1.25_c_float, flag) == 0 .and. flag, "check_f32")
    call expect(rm_first_passing_f32(tol, one, 1.25_c_float, i, flag) == 0 .and. flag .and. i == 1, "first_passing_f32")
    call expect(rm_growth_fit_f32([1.0_c_float, 2.0_c_float], [1.0_c_float, 2.0_c_float], v, w) == 0 &
                .and. v == 1.0_c_float .and. w == 0.0_c_float, "growth_fit_f32")
    call expect(rm_l2_norm_f32(x, v) == 0 .and. v == 5.0_c_float, "l2_norm_f32")
    call expect(rm_l1_norm_f32(x, v) == 0 .and. v == 7.0_c_float, "l1_norm_f32")
    call expect(rm_rel_l2_error_f32(x, y, v) == 0 .and. v == 0.2_c_float, "rel_l2_error_f32")
    call expect(rm_rel_l1_error_f32(x, y, v) == 0 .and. abs(v - one / 7.0_c_float) <= epsilon(one), "rel_l1_error_f32")
    call expect(rm_rel_max_error_f32(x, y, v) == 0 .and. v == 0.25_c_float, "rel_max_error_f32")
    call expect(rm_max_abs_error_f32(x, y, v, i) == 0 .and. v == one .and. i == 2, "max_abs_error_f32")
    call expect(rm_max_ulp_error_f32(e, y, u, i) == 0 .and. u > 0.0_c_double .and. i == 2, "max_ulp_error_f32")
    call expect(rm_max_ulp_distance_f32(x, x, ulps, i) == 0 .and. ulps == 0 .and. i == 1, "max_ulp_distance_f32")
    call expect(rm_max_ulp_distance(e, [3.0_c_double, nearest(4.0_c_double, 1.0_c_double)], ulps, i) == 0 &
                .and. ulps == 1 .and. i == 2, "max_ulp_distance")

    call expect(iand(rm_abs_error_f32(nan, one, v), 255) == RM_INVALID_INPUT, "abs_error_f32 NaN")
    call expect(rm_parse_f32("x", v) /= 0, "parse_f32 bad text")
    call expect(rm_rel_l2_error_f32(x, y(1:1), v) /= 0, "rel_l2_error_f32 unequal lengths")
  end subroutine

  subroutine text_and_tables()
    character(len=8) :: items(4), few(1)
    character(len=32) :: name
    character(len=4096) :: content
    character(len=1) :: tiny_buffer
    character(len=:), allocatable :: text
    character(len=1), parameter :: nl = new_line("a")
    integer :: kind, line, count, columns, header, records, length, index
    type(rm_axis) :: axis

    call expect(rm_list("a,b,c", ",", items, count) == 0 .and. count == 3 .and. items(2) == "b", "list")
    call expect(rm_list_f32("a;b", ";", items, count) == 0 .and. count == 2 .and. items(1) == "a", "list_f32")
    call expect(rm_list("a,b", ",", few, count) /= 0, "list too small")
    call expect(rm_parse_expect("NoValue", kind, name, line) == 0 .and. kind == 1, "parse_expect")
    call expect(rm_parse_expect_f32("-", kind, name, line) == 0 .and. kind == 0, "parse_expect_f32")
    call expect(rm_parse_expect("nonsense", kind, name, line) /= 0, "parse_expect bad text")
    call expect(rm_write_repr_f64(1.5_c_double, text) == 0 .and. text == "1.5", "write_repr_f64")
    call expect(rm_write_repr_f32(2.5_c_float, text) == 0 .and. text == "2.5", "write_repr_f32")
    axis = rm_axis(0, 0.0_c_double, 8.0_c_double)
    call expect(rm_x_bin(axis, 8, 1.5_c_double, kind, index) == 0 .and. kind == 0 .and. index == 1, "x_bin")
    call expect(rm_x_bin_f32(axis, 8, -1.0_c_double, kind, index) == 0 .and. kind == 1, "x_bin_f32 under")
    call expect(rm_x_bin(axis, 0, 1.0_c_double, kind, index) /= 0, "x_bin with no bins")
    call expect(rm_error_bin(8, 0_c_int64_t, .true., index) == 0 .and. index == 0, "error_bin")
    call expect(rm_error_bin_f32(8, 0_c_int64_t, .true., index) == 0 .and. index == 0, "error_bin_f32")
    call expect(rm_parse_table("a" // achar(9) // "b" // nl // "1" // achar(9) // "2" // nl, columns, header, records) == 0 &
                .and. columns == 2 .and. records == 1, "parse_table")
    call expect(rm_parse_table_f32("a" // achar(9) // "b" // nl, columns, header, records) == 0 &
                .and. columns == 2 .and. records == 0, "parse_table_f32")
    call expect(rm_read_file("fpm.toml", content, length) == 0 .and. length > 0 &
                .and. index_of(content, "ricemath_verify"), "read_file")
    call expect(rm_read_file_f32("fpm.toml", content, length) == 0 .and. length > 0, "read_file_f32")
    call expect(rm_read_file("fpm.toml", tiny_buffer, length) /= 0, "read_file small buffer")
    call expect(rm_read_file("no/such/file", content, length) /= 0, "read_file missing")
    call expect(rm_error_kind(RM_FORMAT + 256) == RM_FORMAT, "error_kind")
    call expect(rm_error_kind_name(RM_FORMAT) == "format", "error_kind_name")
  end subroutine

  logical function index_of(content, part)
    character(len=*), intent(in) :: content, part
    index_of = index(content, part) > 0
  end function

  subroutine reports()
    type(rm_tolerance) :: tiers(3)
    type(rm_tolerance_f32) :: tiers32(3)
    type(rm_case) :: cases(1), none(0)
    type(rm_case_f32) :: cases32(1)
    type(rm_axis) :: axis
    character(len=:), allocatable :: text

    tiers = rm_tolerance(RM_ULPS, 0.0_c_double, 0.0_c_double, 1_c_int64_t)
    tiers32 = rm_tolerance_f32(RM_ULPS, 0.0_c_float, 0.0_c_float, 1_c_int64_t)
    axis = rm_axis(0, 0.0_c_double, 2.0_c_double)
    cases(1) = rm_case(0_c_size_t, 1.0_c_double, 1.0_c_double, 1.0_c_double)
    cases32(1) = rm_case_f32(0_c_size_t, 1.0_c_double, 1.0_c_float, 1.0_c_float)

    call expect(rm_write_summary(tiers, axis, cases, text) == 0 .and. len(text) > 0, "write_summary")
    call expect(rm_write_summary(tiers, axis, none, text) == 0, "write_summary with no cases")
    call expect(rm_write_summary_f32(tiers32, axis, cases32, text) == 0 .and. len(text) > 0, "write_summary_f32")
    call expect(rm_write_markdown("Title one", tiers, axis, cases, text) == 0 &
                .and. index(text, "Title one") > 0, "write_markdown")
    call expect(rm_write_markdown_f32("Title two", tiers32, axis, cases32, text) == 0 &
                .and. index(text, "Title two") > 0, "write_markdown_f32")
    axis%kind = 7
    call expect(rm_write_summary(tiers, axis, cases, text) /= 0, "write_summary bad axis")
  end subroutine

end program extra
