//! Native transcript of every fixture row through the numbered WebAssembly ABI.
use core::fmt::Write as _;
use ricemath_verify_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write as _};
type Result<T> = core::result::Result<T, Box<dyn core::error::Error>>;

fn number(s: &str) -> Result<f64> {
    if let Some(hex) = s.strip_prefix("0x") {
        let bits = u64::from_str_radix(hex, 16)?;
        Ok(if hex.len() == 8 {
            f64::from(f32::from_bits(u32::try_from(bits)?))
        } else { f64::from_bits(bits) })
    } else { Ok(s.parse()?) }
}
fn list(s: &str) -> Result<Vec<f64>> {
    if s == "-" || s.is_empty() { Ok(Vec::new()) }
    else { s.split([,, 
