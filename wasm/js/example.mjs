import { readFile } from 'node:fs/promises';
import { load, VerifyError } from './verify.js';

const m = await load(await readFile(process.argv[2]));
console.log(`f32.absError = ${m.f32.absError(1.5, 1.75)}`);
console.log(`f64.ulpDistance = ${m.f64.ulpDistance(1, 1 + Number.EPSILON)}`);
console.log(`f64.l2Norm = ${m.f64.l2Norm([3, 4])}`);
console.log(`f64.parseF64 = ${m.f64.parseF64('2.5')}`);
console.log(`f64.errorBin = ${m.f64.errorBin(8, 3n)}`);
try {
  m.f64.parseF64('2.5x');
} catch (error) {
  if (!(error instanceof VerifyError)) throw error;
  console.log(`error: status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
