package verify

// Version is the release version shared with the Rust crate.
const Version = "0.1.2"

// Float admits float32, float64, and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
