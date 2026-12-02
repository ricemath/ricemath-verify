//! Given f32 values, when formatted, then shortest digits round trip with the required layout.
mod common;

use ricemath_verify::field::{parse_f32, write_repr_f32};

#[derive(Debug)]
struct Fixed {
    bytes: [u8; 64],
    len: usize,
}
impl Fixed {
    fn new() -> Self {
        Self {
            bytes: [0; 64],
            len: 0,
        }
    }
    fn text(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap()
    }
}
impl core::fmt::Write for Fixed {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let end = self.len + s.len();
        self.bytes
            .get_mut(self.len..end)
            .ok_or(core::fmt::Error)?
            .copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

#[test]
fn route_p_round_trip_digits_and_sign() {
    for i in 0..2000_u32 {
        let bits = i * (0x7f7f_ffff / 1999);
        let x = f32::from_bits(bits);
        let mut positive = Fixed::new();
        write_repr_f32(&mut positive, x).unwrap();
        let text = positive.text();
        assert_eq!(parse_f32(text).unwrap().to_bits(), bits, "{text}");
        let mantissa = text.split('e').next().unwrap();
        let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
        assert!(digits.trim_matches('0').len() <= 9, "{text}");
        let mut negative = Fixed::new();
        write_repr_f32(&mut negative, -x).unwrap();
        assert_eq!(negative.text().strip_prefix('-'), Some(text));
        assert_eq!(
            parse_f32(negative.text()).unwrap().to_bits(),
            bits | (1 << 31)
        );
    }
}

#[test]
fn writer_errors_propagate() {
    for x in [
        0.0,
        -0.0,
        0.1,
        1e30,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
    ] {
        let mut full = Fixed {
            bytes: [0; 64],
            len: 64,
        };
        assert!(write_repr_f32(&mut full, x).is_err());
    }
}

#[test]
fn generated_rows_routes_o_and_x() {
    let mut lines = include_str!("data/repr_f32.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    assert_eq!(lines.next(), Some("function\ttype\targs\terror\tvalue\tx"));
    let mut count = 0;
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 6);
        assert_eq!(
            (fields[0], fields[1], fields[3]),
            ("write_repr_f32", "f32", "-")
        );
        let mut output = Fixed::new();
        write_repr_f32(&mut output, common::float::<f32>(fields[2])).unwrap();
        assert_eq!(output.text(), fields[4], "route O: {line}");
        assert_eq!(output.text(), fields[5], "route X: {line}");
        count += 1;
    }
    assert_eq!(count, 40);
    let regression = common::replay_exact("write_repr_f64", "-", |s| {
        let mut output = Fixed::new();
        ricemath_verify::field::write_repr_f64(&mut output, common::float::<f64>(s)).unwrap();
        Ok(output.text().to_owned())
    });
    assert_eq!(regression.counts(), (63, 0, 63));
}
