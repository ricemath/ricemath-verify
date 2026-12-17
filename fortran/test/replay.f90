!> Replays the double precision rows of the reference tables of the repository
!> (tests/fixtures) through the Fortran binding, and checks that bad input gives a status.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_verify
  implicit none

  integer :: failures = 0
  integer :: rows = 0

  call replay_exact("../tests/fixtures/exact.tsv")
  call replay_values("../tests/fixtures/values.tsv")
  call lists_and_errors()

  print '(a,i0,a,i0,a)', "replayed ", rows, " rows, ", failures, " failures"
  if (rows < 1000) then
    print '(a)', "too few rows replayed"
    stop 1
  end if
  if (failures > 0) stop 1

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 20) print '(a)', "FAIL: " // text
  end subroutine

  !> Splits line at tabs into fields; n is the count.
  subroutine split(line, sep, fields, n)
    character(len=*), intent(in) :: line
    character(len=1), intent(in) :: sep
    character(len=512), intent(out) :: fields(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    start = 1
    do i = 1, len(line) + 1
      if (i <= len(line)) then
        if (line(i:i) /= sep) cycle
      end if
      n = n + 1
      if (n > size(fields)) return
      fields(n) = line(start:i - 1)
      start = i + 1
    end do
  end subroutine

  function bits_to_real(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    integer(c_int64_t) :: v
    integer :: i, digit
    v = 0
    do i = 3, len_trim(text)
      digit = index("0123456789abcdef", text(i:i)) - 1
      v = ior(ishft(v, 4), int(digit, c_int64_t))
    end do
    x = transfer(v, x)
  end function


  function same_bits(a, b) result(ok)
    real(c_double), intent(in) :: a, b
    logical :: ok
    ok = (transfer(a, 1_c_int64_t) == transfer(b, 1_c_int64_t))
  end function

  function text_to_real(text) result(x)
    character(len=*), intent(in) :: text
    real(c_double) :: x
    integer :: ios
    read (text, *, iostat=ios) x
    if (ios /= 0) x = -1.0_c_double
  end function

  function tolerance_of(token) result(t)
    character(len=*), intent(in) :: token
    type(rm_tolerance) :: t
    integer :: c1, c2
    if (token(1:5) == "ulps:") then
      t%kind = RM_ULPS
      t%ulps = int_text(token(6:))
    else
      t%kind = RM_ABS_REL
      c1 = index(token, ":")
      c2 = c1 + index(token(c1 + 1:), ":")
      t%abs = bits_to_real(token(c1 + 1:c2 - 1))
      t%rel = bits_to_real(token(c2 + 1:))
    end if
  end function

  subroutine replay_exact(path)
    character(len=*), intent(in) :: path
    character(len=4096) :: line
    character(len=512) :: f(8), a(8)
    integer :: unit, ios, n, na, status, match, tag
    integer(c_int64_t) :: dist
    logical :: present, passed
    real(c_double) :: v
    type(rm_tolerance) :: tol

    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open " // path)
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(trim(line), achar(9), f, n)
      if (n < 5 .or. f(2) /= "f64") cycle
      call split(trim(f(3)), ",", a, na)
      select case (trim(f(1)))
      case ("ulp_distance")
        status = rm_ulp_distance(bits_to_real(a(1)), bits_to_real(a(2)), dist, present)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("ulp_distance expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("ulp_distance status " // trim(f(3)))
        else if (trim(f(5)) == "none") then
          if (present) call fail("ulp_distance expected none " // trim(f(3)))
        else
          if (.not. present) then
            call fail("ulp_distance expected a value " // trim(f(3)))
          else if (dist /= int_text(f(5))) then
            call fail("ulp_distance value " // trim(f(3)))
          end if
        end if
      case ("ulp_size")
        status = rm_ulp_size(bits_to_real(a(1)), v)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("ulp_size expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("ulp_size status " // trim(f(3)))
        else if (.not. same_bits(v, bits_to_real(f(5)))) then
          call fail("ulp_size value " // trim(f(3)))
        end if
      case ("class_match")
        status = rm_class_match(bits_to_real(a(1)), bits_to_real(a(2)), match)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("class_match expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("class_match status " // trim(f(3)))
        else if ((match == 1) .neqv. (trim(f(5)) == "true")) then
          call fail("class_match value " // trim(f(3)))
        end if
      case ("class")
        status = rm_class(bits_to_real(a(1)), tag)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("class expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("class status " // trim(f(3)))
        end if
      case ("abs_error")
        status = rm_abs_error(bits_to_real(a(1)), bits_to_real(a(2)), v)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("abs_error expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("abs_error status " // trim(f(3)))
        else if (.not. same_bits(v, bits_to_real(f(5)))) then
          call fail("abs_error value " // trim(f(3)))
        end if
      case ("check")
        tol = tolerance_of(trim(a(1)))
        status = rm_check(tol, bits_to_real(a(2)), bits_to_real(a(3)), passed)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("check expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("check status " // trim(f(3)))
        else if (passed .neqv. (trim(f(5)) == "true")) then
          call fail("check value " // trim(f(3)))
        end if
      case ("first_passing")
        call first_passing_row(a, na, f)
      end select
    end do
    close (unit)
  end subroutine

  !> An unsigned 64 bit count, kept in the bits of a signed integer as the binding does.
  function int_text(text) result(v)
    character(len=*), intent(in) :: text
    integer(c_int64_t) :: v
    integer(16) :: wide
    read (text, *) wide
    if (wide > int(huge(v), 16)) wide = wide - 2_16**64
    v = int(wide, c_int64_t)
  end function

  subroutine first_passing_row(a, na, f)
    character(len=512), intent(in) :: a(:), f(:)
    integer, intent(in) :: na
    type(rm_tolerance) :: tiers(8)
    integer :: i, status, tier
    logical :: present
    do i = 1, na - 2
      tiers(i) = tolerance_of(trim(a(i)))
    end do
    status = rm_first_passing(tiers(1:na - 2), bits_to_real(a(na - 1)), bits_to_real(a(na)), tier, present)
    rows = rows + 1
    if (trim(f(4)) /= "-") then
      if (status == 0) call fail("first_passing expected an error")
    else if (status /= 0) then
      call fail("first_passing status")
    else if (trim(f(5)) == "none") then
      if (present) call fail("first_passing expected none")
    else if (.not. present .or. tier /= int(int_text(f(5)))) then
      call fail("first_passing index")
    end if
  end subroutine

  !> The bound of values.tsv: |y - o| <= k * (eps * |o| + tiny).
  function within(y, o_text, k_text) result(ok)
    real(c_double), intent(in) :: y
    character(len=*), intent(in) :: o_text, k_text
    logical :: ok
    real(c_double) :: o
    o = text_to_real(o_text)
    ok = abs(y - o) <= text_to_real(k_text) * (epsilon(o) * abs(o) + tiny(o))
  end function

  subroutine replay_values(path)
    character(len=*), intent(in) :: path
    character(len=4096) :: line
    character(len=512) :: f(8), a(8)
    integer :: unit, ios, n, na, status
    real(c_double) :: v
    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open " // path)
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#" .or. line(1:8) == "function") cycle
      call split(trim(line), achar(9), f, n)
      if (n < 5 .or. f(2) /= "f64") cycle
      call split(trim(f(3)), ",", a, na)
      if (trim(f(1)) == "rel_error") then
        status = rm_rel_error(bits_to_real(a(1)), bits_to_real(a(2)), v)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("rel_error expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("rel_error status " // trim(f(3)))
        else if (.not. within(v, f(5), f(6))) then
          call fail("rel_error value " // trim(f(3)))
        end if
      else if (trim(f(1)) == "ulp_error") then
        status = rm_ulp_error(bits_to_real(a(1)), bits_to_real(a(2)), v)
        rows = rows + 1
        if (trim(f(4)) /= "-") then
          if (status == 0) call fail("ulp_error expected an error " // trim(f(3)))
        else if (status /= 0) then
          call fail("ulp_error status " // trim(f(3)))
        else if (.not. within(v, f(5), f(6))) then
          call fail("ulp_error value " // trim(f(3)))
        end if
      end if
    end do
    close (unit)
  end subroutine

  !> Functions on lists, text and bad input: results come back as statuses, the process goes on.
  subroutine lists_and_errors()
    real(c_double) :: v, w
    real(c_double), parameter :: nan = transfer(int(z"7FF8000000000000", c_int64_t), 1.0_c_double)
    real(c_double) :: e(3), g(3), g2(2)
    integer :: status, idx
    type(rm_tolerance) :: tol(2)
    logical :: present
    integer :: tier

    e = [1.0_c_double, 2.0_c_double, 3.0_c_double]
    g = [1.0_c_double, 2.5_c_double, 3.0_c_double]
    g2 = [1.0_c_double, 2.0_c_double]

    rows = rows + 1
    status = rm_l2_norm([3.0_c_double, 4.0_c_double], v)
    if (status /= 0 .or. .not. same_bits(v, 5.0_c_double)) call fail("l2_norm 3 4")
    rows = rows + 1
    status = rm_l1_norm([3.0_c_double, -4.0_c_double], v)
    if (status /= 0 .or. .not. same_bits(v, 7.0_c_double)) call fail("l1_norm 3 -4")
    rows = rows + 1
    status = rm_max_abs_error(e, g, v, idx)
    if (status /= 0 .or. .not. same_bits(v, 0.5_c_double) .or. idx /= 2) call fail("max_abs_error")
    rows = rows + 1
    status = rm_rel_max_error(e, g, v)
    if (status /= 0 .or. .not. same_bits(v, 0.5_c_double / 3.0_c_double)) call fail("rel_max_error")
    rows = rows + 1
    status = rm_rel_l1_error(e, g, v)
    if (status /= 0 .or. .not. same_bits(v, 0.5_c_double / 6.0_c_double)) call fail("rel_l1_error")
    rows = rows + 1
    status = rm_rel_l2_error(e, g, v)
    if (status /= 0 .or. abs(v - 0.5_c_double / sqrt(14.0_c_double)) > 1.0e-15_c_double) call fail("rel_l2_error")
    rows = rows + 1
    status = rm_max_ulp_error(e, g, v, idx)
    if (status /= 0 .or. idx /= 2 .or. v <= 0.0_c_double) call fail("max_ulp_error")
    rows = rows + 1
    status = rm_parse_f64("1.5", v)
    if (status /= 0 .or. .not. same_bits(v, 1.5_c_double)) call fail("parse_f64 1.5")
    rows = rows + 1
    status = rm_min_abs(1.0_c_double, 1.25_c_double, v)
    status = status + rm_min_rel(1.0_c_double, 1.25_c_double, w)
    if (status /= 0 .or. .not. same_bits(v, 0.25_c_double) .or. .not. same_bits(w, 0.25_c_double)) call fail("min_abs and min_rel")
    rows = rows + 1
    status = rm_signed_ulp_error(1.0_c_double, 1.0_c_double, v)
    if (status /= 0 .or. .not. same_bits(v, 0.0_c_double)) call fail("signed_ulp_error equal")
    rows = rows + 1
    status = rm_growth_fit([1.0_c_double, 2.0_c_double, 4.0_c_double], [1.0_c_double, 2.0_c_double, 4.0_c_double], v, w)
    if (status /= 0 .or. abs(v - 1.0_c_double) > 1.0e-12_c_double) call fail("growth_fit slope 1")
    rows = rows + 1
    tol(1) = rm_tolerance(RM_ULPS, 0.0_c_double, 0.0_c_double, 0_c_int64_t)
    tol(2) = rm_tolerance(RM_ABS_REL, 0.5_c_double, 0.0_c_double, 0_c_int64_t)
    status = rm_first_passing(tol, 1.0_c_double, 1.25_c_double, tier, present)
    if (status /= 0 .or. .not. present .or. tier /= 1) call fail("first_passing second tier")
    rows = rows + 1
    if (len(rm_version()) == 0) call fail("version is empty")

    ! Bad input: each call must return a status, not stop the process.
    rows = rows + 1
    if (rm_abs_error(nan, 1.0_c_double, v) == 0) call fail("abs_error with NaN returned ok")
    rows = rows + 1
    if (rm_rel_l2_error(e, g2, v) == 0) call fail("rel_l2_error with unequal lengths returned ok")
    rows = rows + 1
    if (rm_parse_f64("not a number", v) == 0) call fail("parse_f64 of text returned ok")
    rows = rows + 1
    if (rm_first_passing(tol(1:0), 1.0_c_double, 1.0_c_double, tier, present) == 0) call fail("empty tier list returned ok")
    rows = rows + 1
    if (rm_l2_norm([nan], v) == 0) call fail("l2_norm of NaN returned ok")
    rows = rows + 1
    if (iand(rm_abs_error(nan, 1.0_c_double, v), 255) /= RM_INVALID_INPUT) call fail("kind of the NaN error")
    rows = rows + 1
    if (rm_error_message(RM_INVALID_INPUT) /= "invalid input") call fail("error message")
  end subroutine

end program replay
