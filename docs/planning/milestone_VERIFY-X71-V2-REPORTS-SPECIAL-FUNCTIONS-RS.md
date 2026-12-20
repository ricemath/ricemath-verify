# Milestone VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS: verify: add V2 reports (special functions, Bessel, steam, solar position)

- VERIFY-X70-RUST-TARGET-RUNNER-FOR-RUSTF-RS | verify: add Rust target runner for rustfft, oxifft, scirs2-fft, apollo-fft in FFT report | 2a4cb687cf58080e6212ffef370d3d66309f90de
- VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-1 | verify X71: audit existing V2 report functions and build special functions and Bessel | def40f65a12ad3f5b20d8ce5d46879812738bb1d
- VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-2 | verify X71: build steam tables and solar position in the Rust crate | none (closed without a recorded merge)
  - VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-2-1 | verify X71: declare steam and solar modules in the Rust crate src/lib.rs | b8e71389772c4ae508439c53931c2b1b6383480e
  - VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-2-2 | verify X71: IAPWS-IF97 oracle model and regenerated steam fixtures | 9635833e696c43f4499215269186e9e4951f826b
  - VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-2-3 | verify X71: solar position oracle models and regenerated solar fixtures | 6f40925798300badc962618ab5a7a3d2fa599278
- VERIFY-X71-V2-REPORTS-SPECIAL-FUNCTIONS-RS-3 | verify X71: write the V2 reports expansion document and pass the gate | 366b7c48121ef5a95a0d71e408b51e16f1729176
