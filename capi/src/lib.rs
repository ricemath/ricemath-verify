#[cfg(test)]
mod tests {
    use super::*;
    use core::{ffi::CStr, mem::{size_of, offset_of}, ptr};
    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmVerifyErrorDetail>(), 208);
        assert_eq!([offset_of!(RmVerifyErrorDetail, code), offset_of!(RmVerifyErrorDetail, set), offset_of!(RmVerifyErrorDetail, expected), offset_of!(RmVerifyErrorDetail, found), offset_of!(RmVerifyErrorDetail, index), offset_of!(RmVerifyErrorDetail, expected_value), offset_of!(RmVerifyErrorDetail, found_value), offset_of!(RmVerifyErrorDetail, field), offset_of!(RmVerifyErrorDetail, reason)], [0,4,8,16,24,32,40,48,80]);
    }
    macro_rules! precision_test {
        ($test:ident, $float:ty, $bits:ty, $func:ident) => {
            #[test]
            fn $test() {
                let mut count = 0;
                for line in include_str!("../../tests/fixtures/exact.tsv").lines() {
                    let mut cols = line.split('\t');
                    if cols.next() != Some("class") || cols.next() != Some(stringify!($float)) { continue; }
                    let hex = cols.next().unwrap().strip_prefix("0x").unwrap();
                    let x = <$float>::from_bits(<$bits>::from_str_radix(hex, 16).unwrap());
                    let mut out = -1;
                    let mut detail = RmVerifyErrorDetail::default();
                    detail.code = 99;
                    // SAFETY: both output objects are valid and disjoint.
                    assert_eq!(unsafe { $func(x, &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(out, class_code(ricemath_verify::class(x)));
                    assert_eq!(detail, RmVerifyErrorDetail::default());
                    // SAFETY: a null detail is permitted; out is valid.
                    assert_eq!(unsafe { $func(x, &raw mut out, ptr::null_mut()) }, 0);
                    // SAFETY: null output pointers are checked before use.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), &raw mut detail) }, 517);
                    assert_eq!(detail.code, 517);
                    assert_eq!(text(&detail.field), "out");
                    assert_eq!(text(&detail.reason), "the pointer is null");
                    // SAFETY: null pointers are checked or optional.
                    assert_eq!(unsafe { $func(x, ptr::null_mut(), ptr::null_mut()) }, 517);
                    count += 1;
                }
                assert_eq!(count, 68);
            }
        };
    }
    fn text(chars: &[c_char]) -> &str {
        let end = chars.iter().position(|&c| c == 0).unwrap();
        // SAFETY: c_char has byte alignment and the slice has end initialized bytes.
        let bytes = unsafe { core::slice::from_raw_parts(chars.as_ptr().cast::<u8>(), end) };
        core::str::from_utf8(bytes).unwrap()
    }
    precision_test!(class_f64, f64, u64, rm_verify_class);
    precision_test!(class_f32, f32, u32, rm_verify_class_f32);
    #[test]
    fn errors_and_write_order() {
        let mut out = 42;
        let mut detail = RmVerifyErrorDetail::default();
        let result = run(&[(false, "out")], &[&["expected"], &["got"]], || {
            ricemath_verify::abs_error(f64::NAN, 0.0).map(|v| { out = v.to_bits(); })
        });
        assert_eq!(finish(result, &raw mut detail), 257);
        assert_eq!(out, 42);
        assert_eq!(text(&detail.field), "expected");
        assert_eq!(text(&detail.reason), "must be finite");
        let result = run(&[(true, "a"), (true, "b")], &[], || -> Result<(), Error> { panic!("must not run") });
        assert_eq!(finish(result, &raw mut detail), 261);
        assert_eq!(text(&detail.field), "a");
    }
    #[test]
    fn fixed_functions_and_details() {
        for (kind, name) in ["ok", "invalid_input", "no_value", "format", "io", "null_pointer", "panic", "unknown_error"].iter().enumerate() {
            let code = i32::try_from(kind).unwrap() + 512;
            assert_eq!(rm_verify_error_kind(code), i32::try_from(kind).unwrap());
            // SAFETY: the fixed function returns a static terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_verify_error_kind_name(code)) }.to_str().unwrap(), *name);
        }
        // SAFETY: the version is a static terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_verify_version()) }.to_str().unwrap(), ricemath_verify::VERSION);
        let fault = fault_of(&Error::Format { line: 12, reason: "bad row" }, &[]).detail();
        assert_eq!((fault.code, fault.set, fault.index), (3, RM_VERIFY_DETAIL_INDEX, 12));
        for error in [Error::NoValue { reason: "overflow" }, Error::Io { reason: "read failed" }] {
            assert_eq!(fault_of(&error, &[]).detail().code, error_code(&error, &[]));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_and_utf8() {
        let mut detail = RmVerifyErrorDetail::default();
        let result = run(&[], &[], || -> Result<(), Error> { panic!("test panic") });
        assert_eq!(finish(result, &raw mut detail), RM_VERIFY_PANIC);
        assert_eq!(text(&detail.reason), "the library had an internal error");
        let fault = fault_of(&Error::InvalidInput { name: "éééééééééééééééé", reason: "bad" }, &[]).detail();
        assert_eq!(text(&fault.field).len(), 30);
        assert_eq!(fault.field.last(), Some(&0));
    }
}
