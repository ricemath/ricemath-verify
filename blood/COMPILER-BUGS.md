# Blood compiler fault reports

This file records compiler faults found by this port for Blood developers.
Each fault includes a standalone reproducer and the observed diagnostics.

No compiler faults have been confirmed. No public function is omitted.

## Required parts of each fault section

- Smallest complete reproducer, in a Blood code block.
- Complete `package.blood`, in a separate code block.
- Exact commands, including offline variables, memory limit and priority.
- Exact `blood --version` output.
- OS version and processor architecture, without identifying machine details.
- Expected output.
- Actual output, with full diagnostic messages.
- Workaround.
- Useful attempts and reproducer sizes.

Keep failing programs outside the workspace, in disposable `target/blood/` work.

## Language differences

Blood has no Rust `core::fmt::Write` trait or lifetime-parameterized string iterator.
The port defines `Write` and `WriteError` for fallible text writers; the string
implementation appends text. `List.next` returns an owned string. Its cursor stays
lazy, and it preserves the original separators and empty-item checks.

```blood
namespace demo
pub fn main() fails { ricemath_verify.Error, ricemath_verify.WriteError } {
    let items = ricemath_verify.list("a,b", 44)?
    assert(items.next() == .Some("a"))
    let text = ""
    ricemath_verify.write_repr_f64(mut text, 1.25)?
    assert(text == "1.25")
}
```

Use this demonstration in a separate workspace member with
`Package { name: "demo", entry: "demo.main", caps: [], deps: [Dep { name: "ricemath_verify" }] }`.
Shortest-digit formatting uses the native standard-library formatter and then
applies the Rust notation cutoffs. Blood strings own their storage, so this
adaptation does not provide Rust's fixed-stack-buffer allocation behavior.

## Decimal NaN sign adaptation (standard library behavior)

This is a parity adaptation, not a confirmed compiler fault. The native decimal
parser canonicalizes `-nan` to a positive quiet NaN. Rust preserves its sign.
The field wrappers restore the sign bit after a successful NaN parse. Both
precisions have regression assertions, and replay compares their exact bits.

Small demonstration (no dependencies or host capabilities):

```blood
namespace demo
pub fn main() {
    let x = std.num.parse_f64("-nan") catch { std.Malformed => { return } }
    assert(std.f64.to_bits(x) == 0x7ff8000000000000)
}
```

```blood
Package { name: "demo", entry: "demo.main", caps: [] }
```

The observed result above is Blood 0.0.25 behavior. The port returns
`0xfff8000000000000` for f64 and `0xffc00000` for f32, matching the fresh Rust
computation. No function is omitted.
