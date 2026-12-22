//! Runner of the rustfft target. Usage: target-rustfft <dft|rfft> <f64|f32>.
//!
//! Input on stdin: one float per line (a complex value is two lines, re then im). Output on
//! stdout: the first line is the output type, then one float per line (interleaved complex).
//! A refused input exits with code 2 and a message on stderr.

use rustfft::num_complex::Complex;
use rustfft::FftPlanner;
use std::io::Read;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: target-rustfft <dft|rfft> <f64|f32>");
        std::process::exit(2);
    }
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        eprintln!("stdin");
        std::process::exit(2);
    }
    let values: Vec<f64> = text.lines().filter_map(|l| l.trim().parse().ok()).collect();
    let rfft = args[1] == "rfft";
    let xs: Vec<Complex<f64>> = if rfft {
        values.iter().map(|&v| Complex::new(v, 0.0)).collect()
    } else {
        values.chunks(2).map(|c| Complex::new(c[0], c[1])).collect()
    };
    if xs.is_empty() {
        eprintln!("empty input");
        std::process::exit(2);
    }
    let keep = if rfft { xs.len() / 2 + 1 } else { xs.len() };
    let out: Vec<(f64, f64)> = if args[2] == "f32" {
        let mut buf: Vec<Complex<f32>> =
            xs.iter().map(|c| Complex::new(c.re as f32, c.im as f32)).collect();
        FftPlanner::<f32>::new().plan_fft_forward(buf.len()).process(&mut buf);
        buf.iter().take(keep).map(|c| (f64::from(c.re), f64::from(c.im))).collect()
    } else {
        let mut buf = xs;
        FftPlanner::<f64>::new().plan_fft_forward(buf.len()).process(&mut buf);
        buf.iter().take(keep).map(|c| (c.re, c.im)).collect()
    };
    let mut text = format!("complex{}\n", args[2]);
    for (re, im) in out {
        text.push_str(&format!("{re:e}\n{im:e}\n"));
    }
    print!("{text}");
}
