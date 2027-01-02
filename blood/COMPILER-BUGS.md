# Blood compiler fault reports

This file records compiler faults found by this port for Blood developers.
Each fault includes a standalone reproducer and the observed diagnostics.

One fault is confirmed (section below). No public function is omitted.

## Shortest text of an f64 that is a tie between two 17 digit decimals

`std.text.push_f64_shortest` writes `2.0265579223632812e-6` for the value with bits `0x3ec1000000000000`. The exact
value is 2.02655792236328125e-06, half way between the two 17 digit decimals. The Rust standard library writes
`2.0265579223632813e-06` (the same digits, the last one rounded up), so the markdown report of an f32 score whose
largest error is this value differs from the Rust text in the last digit.

```blood
namespace tie
pub fn main() needs { std.sys.Stdio } {
    let text = ""
    std.text.push_f64_shortest(mut text, std.f64.from_bits(0x3ec1000000000000))
    std.sys.Stdio.eprintln(text)
}
```

package.blood (with a workspace.blood `Workspace { members: ["."], toolchain: "0.0.25" }`):

```blood
Package { name: "tie", entry: "tie.main", deps: [], caps: [.Stdio] }
```

Commands: `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 blood run`. `blood --version`: `blood 0.0.25 (store vintage #e480e909)`.
System: Linux 7.0.0-44-generic, x86_64.

Expected: `2.0265579223632813e-6` (as Rust `{:?}` of the f64, digits before the exponent mark). Actual: `2.0265579223632812e-6`.

Workaround: the table has no `write_markdown_f32` line for that one score (`examples/blood_table/score.rs`, set 1 of the
f32 cases); the other lines of both precisions match. Notes: all other markdown lines match bit for bit.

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
