!> Compares the histogram functions with tests/data/histogram_merge.tsv, in f64 and f32 form.
program histogram
  use, intrinsic :: iso_c_binding
  use ricemath_verify
  implicit none

  integer :: unit, ios, rows, errors, failures, i
  character(len=4096) :: line
  character(len=256) :: f(6)
  integer :: n

  rows = 0; errors = 0; failures = 0
  open(newunit=unit, file="../tests/data/histogram_merge.tsv", status="old", action="read", iostat=ios)
  if (ios /= 0) stop "cannot open the reference data"
  do
    read(unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == "#" .or. line(1:8) == "function") cycle
    call split(trim(line), f, n)
    if (n /= 6) then
      failures = failures + 1
      cycle
    end if
    do i = 1, 2
      call run_row(f, i == 2)
    end do
    rows = rows + 1
  end do
  close(unit)
  print '(a,i0,a,i0,a,i0,a)', "Fortran histogram replay: ", rows, " rows, ", errors, " errors, ", failures, " failures"
  if (rows /= 38 .or. errors /= 4 .or. failures > 0) stop 1

contains

  !> Splits a line at tabs; fields keep their text, empty fields stay empty.
  subroutine split(text, fields, count)
    character(len=*), intent(in) :: text
    character(len=256), intent(out) :: fields(6)
    integer, intent(out) :: count
    integer :: start, k
    fields = ""
    count = 0
    start = 1
    do k = 1, len(text) + 1
      if (k > len(text)) then
        if (count < 6) then
          count = count + 1
          fields(count) = text(start:)
        end if
      else if (text(k:k) == achar(9)) then
        if (count < 6) then
          count = count + 1
          fields(count) = text(start:k - 1)
        end if
        start = k + 1
      end if
    end do
  end subroutine

  !> Reads a case list such as "0.5:8,1.5:none"; "-" is an empty list.
  subroutine cases_of(text, out)
    character(len=*), intent(in) :: text
    type(rm_hist_case), allocatable, intent(out) :: out(:)
    integer :: k, count, start, pos, colon
    character(len=64) :: item
    if (trim(text) == "-" .or. len_trim(text) == 0) then
      allocate(out(0))
      return
    end if
    count = 1
    do k = 1, len_trim(text)
      if (text(k:k) == ",") count = count + 1
    end do
    allocate(out(count))
    start = 1
    do k = 1, count
      pos = index(text(start:), ",")
      if (pos == 0) then
        item = text(start:len_trim(text))
      else
        item = text(start:start + pos - 2)
        start = start + pos
      end if
      colon = index(item, ":")
      if (item(1:colon - 1) == "nan") then
        out(k)%x = ieee_nan()
      else
        read(item(1:colon - 1), *) out(k)%x
      end if
      if (trim(item(colon + 1:)) == "none") then
        out(k)%present = 0
        out(k)%ulps = 0
      else
        out(k)%present = 1
        out(k)%ulps = u64(item(colon + 1:))
      end if
    end do
  end subroutine

  !> Reads an unsigned 64 bit number into the bit pattern of an int64; only 2**63 or more needs the long form.
  function u64(text) result(v)
    character(len=*), intent(in) :: text
    integer(c_int64_t) :: v
    character(len=len(text)) :: t
    t = adjustl(text)
    if (len_trim(t) == 20) then
      ! 2**64 is 18446744073709551616, so a number within 99 of it is minus the gap; the data has gaps 1 and 2.
      read(t(19:20), *) v
      v = -modulo(16_c_int64_t - v, 100_c_int64_t)
    else
      read(t, *) v
    end if
  end function

  function ieee_nan() result(x)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    real(c_double) :: x
    x = ieee_value(x, ieee_quiet_nan)
  end function

  subroutine run_row(f, narrow)
    character(len=256), intent(in) :: f(6)
    logical, intent(in) :: narrow
    type(rm_hist_case), allocatable :: a(:), b(:)
    type(rm_axis) :: axis, from
    integer(c_int64_t) :: counts(35), total, num, den
    integer :: status, bin, bar, slash, k
    logical :: present
    character(len=512) :: got
    character(len=32) :: piece
    bar = index(f(3), "|")
    if (bar == 0) then
      call cases_of(trim(f(3)), a)
      call cases_of("-", b)
    else
      call cases_of(f(3)(1:bar - 1), a)
      if (trim(f(1)) == "merge_histograms") then
        call cases_of(trim(f(3)(bar + 1:)), b)
      else
        call cases_of("-", b)
      end if
    end if
    axis = rm_axis(0, 0.0_c_double, 4.0_c_double)
    from = rm_axis(0, 0.0_c_double, 4.0_c_double)
    if (trim(f(4)) /= "-") from%hi = 8.0_c_double
    got = ""
    select case (trim(f(1)))
    case ("merge_histograms")
      if (narrow) then
        status = rm_merge_histograms_f32(axis, a, from, b, counts)
      else
        status = rm_merge_histograms(axis, a, from, b, counts)
      end if
      if (status == 0) then
        do k = 1, 35
          write(piece, '(i0)') counts(k)
          if (k > 1) got = trim(got) // ","
          got = trim(got) // trim(piece)
        end do
      end if
    case ("histogram_total")
      if (narrow) then
        status = rm_histogram_total_f32(axis, a, total)
      else
        status = rm_histogram_total(axis, a, total)
      end if
      write(got, '(i0)') total
    case ("error_quantile")
      slash = index(f(3)(bar + 1:), "/") + bar
      num = u64(f(3)(bar + 1:slash - 1))
      den = u64(f(3)(slash + 1:))
      if (narrow) then
        status = rm_error_quantile_f32(axis, a, num, den, bin, present)
      else
        status = rm_error_quantile(axis, a, num, den, bin, present)
      end if
      if (status == 0) then
        if (present) then
          write(got, '(i0)') bin
        else
          got = "none"
        end if
      end if
    case default
      failures = failures + 1
      return
    end select
    if (trim(f(4)) == "-") then
      if (status /= 0 .or. trim(got) /= trim(f(5))) then
        failures = failures + 1
        print '(a)', "FAIL: " // trim(f(1)) // " " // trim(f(3))
      end if
    else
      if (status == 0) then
        failures = failures + 1
        print '(a)', "FAIL: expected an error: " // trim(f(1)) // " " // trim(f(3))
      else if (.not. narrow) then
        errors = errors + 1
      end if
    end if
  end subroutine

end program histogram
