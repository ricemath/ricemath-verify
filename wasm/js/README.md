# @ricemath/verify

JavaScript wrapper of the ricemath-verify WebAssembly module: accuracy scoring of floating-point results
(ULP error, relative error, tolerance tiers, norms). The package holds the module file `verify.wasm`; the
wrapper computes nothing, every number comes from the module.

## Install

```sh
npm install @ricemath/verify
```

Node 22 or later. In a browser, `load()` fetches `verify.wasm` next to `verify.js`.

## Example (Node)

```js
import { load, VerifyError } from '@ricemath/verify';

const m = await load(); // loads the packaged verify.wasm
console.log(m.version);
console.log(m.f64.absError(1.5, 1.75));
try {
  m.f64.parseF64('2.5x');
} catch (error) {
  if (error instanceof VerifyError) console.log(error.code, error.input);
}
```

`load(bytes)` still takes the module bytes or a compiled `WebAssembly.Module`.

## Documentation

The functions, the argument rules and the status codes are in
[docs/wasm.md](https://github.com/ricemath/ricemath-verify-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
