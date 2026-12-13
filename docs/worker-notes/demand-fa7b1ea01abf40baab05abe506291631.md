I will inspect the repository plan and provenance, then reproduce the failing checks for the tolerance, histogram, ULP, and vector task.
I will preserve the authorized branch, fixtures, gate rules, and unrelated changes.
I will fix the demonstrated cause, run focused tests, and run the declared project gate before handoff.
The four task-specific Rust tests pass; the supplied TAP lines are successful checks, and the reported failure is a gate timeout. I am reproducing the whole gate to locate the actual blocking step.
