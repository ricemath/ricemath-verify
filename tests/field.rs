//! Replay routes O and X and route P properties for the fixture field decoders.
mod common;

use ricemath_verify::field::{Expect, list, parse_expect, parse_f32, parse_f64, write_repr_f64};

#[test]
fn numbers_replay_every_row() {
    let r = common::replay_exact("parse_f64", "f64", |s| {
        parse_f64(&common::unescape(s)).map(|x| {
            if x.is_nan() {
                "nan".to_string()
            } else {
                common::hex(x)
            }
        })
    });
    assert_eq!(r.counts(), (82, 28, 54));
    let r = common::replay_exact("parse_f32", "f32", |s| {
        parse_f32(&common::unescape(s)).map(|x| {
            if x.is_nan() {
                "nan".to_string()
            } else {
                common::hex(x)
            }
        })
    });
    assert_eq!(r.counts(), (82, 28, 54));
}

#[test]
fn expectations_replay_every_row() {
    let r = common::replay_exact("parse_expect", "-", |s| {
        parse_expect(&common::unescape(s)).map(|e| match e {
            Expect::Value => "value".to_string(),
            Expect::NoValue => "NoValue".to_string(),
            Expect::Io => "Io".to_string(),
            Expect::InvalidInput(name) => format!("InvalidInput:{name}"),
            Expect::Format(line) => format!("Format:{line}"),
        })
    });
    assert_eq!(r.counts(), (17, 11, 0));
}

#[test]
fn lists_replay_every_row() {
    let r = common::replay_exact("list", "-", |s| {
        let text = common::unescape(s);
        let (separator, text) = text.split_once('|').unwrap();
        let items: Vec<_> = list(text, separator.chars().next().unwrap())?.collect();
        Ok(format!("{}:{}", items.len(), items.join("|")))
    });
    assert_eq!(r.counts(), (11, 5, 0));
}

#[test]
fn representations_replay_every_row() {
    let r = common::replay_exact("write_repr_f64", "-", |s| {
        let mut text = String::new();
        write_repr_f64(&mut text, common::float::<f64>(s)).unwrap();
        Ok(text)
    });
    assert_eq!(r.counts(), (63, 0, 63));
}

#[test]
fn finite_f64_representations_round_trip() {
    for start in [
        0,
        1,
        0x000F_FFFF_FFFF_FFF0,
        0x3FEF_FFFF_FFFF_FFF0,
        0x7FEF_FFFF_FFFF_FFF0,
    ] {
        for offset in 0..16 {
            for sign in [0, 1_u64 << 63] {
                let bits = (start + offset) | sign;
                let x = f64::from_bits(bits);
                let mut text = String::new();
                write_repr_f64(&mut text, x).unwrap();
                assert_eq!(parse_f64(&text).unwrap().to_bits(), bits, "{text}");
                let digits = |s: &str| s.chars().filter(char::is_ascii_digit).count();
                let scientific = format!("{x:e}");
                let mantissa = scientific.split('e').next().unwrap();
                // Fixed notation adds only place-holding zeros and the mandatory .0.
                if text.contains('e') {
                    assert_eq!(digits(text.split('e').next().unwrap()), digits(mantissa));
                }
            }
        }
    }
}

#[test]
fn finite_f32_display_round_trips() {
    for start in [0, 1, 0x007F_FFF0, 0x3F7F_FFF0, 0x7F7F_FFF0] {
        for offset in 0..16 {
            for sign in [0, 1_u32 << 31] {
                let bits = (start + offset) | sign;
                let text = f32::from_bits(bits).to_string();
                assert_eq!(parse_f32(&text).unwrap().to_bits(), bits);
            }
        }
    }
}

#[test]
fn joined_lists_preserve_items() {
    for separator in [',', ';'] {
        for k in 0..32 {
            let items: Vec<_> = (0..k).map(|i| format!("item{i}")).collect();
            let text = if k == 0 {
                "-".to_string()
            } else {
                items.join(&separator.to_string())
            };
            let parsed = list(&text, separator).unwrap();
            assert_eq!(parsed.clone().count(), k);
            assert_eq!(parsed.collect::<Vec<_>>(), items);
        }
    }
}

#[test]
fn invalid_input_tokens_borrow_the_name() {
    for name in ["x", "a_0", "Z9", "123"] {
        assert_eq!(
            parse_expect(&format!("InvalidInput:{name}")),
            Ok(Expect::InvalidInput(name))
        );
    }
    for text in [
        "InvalidInput:",
        "InvalidInput:é",
        "InvalidInput:a-b",
        "Format:0",
        "Format:+1",
        "Format:01",
    ] {
        assert!(parse_expect(text).is_err(), "{text}");
    }
    assert_eq!(
        parse_expect(&format!("Format:{}", usize::MAX)),
        Ok(Expect::Format(usize::MAX))
    );
    assert!(parse_expect(&format!("Format:{}0", usize::MAX)).is_err());
}

#[test]
fn representation_propagates_writer_errors() {
    struct Refuse;
    impl core::fmt::Write for Refuse {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    for x in [0.0, -0.0, 1.25, 1e100, f64::INFINITY, f64::NAN] {
        assert!(write_repr_f64(&mut Refuse, x).is_err());
    }
}
