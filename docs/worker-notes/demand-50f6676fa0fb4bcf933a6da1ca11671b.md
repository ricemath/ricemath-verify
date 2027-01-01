Trace the reported batch number-form generator failure against the current checkout.
Keep the existing batch API and benchmark work; repair only the integration needed for focused checks.
Run focused tests through mw-test; leave the full gate to merge tests as instructed.
Confirmed generator looks up absent batch bindings before checking unavailable forms; CodeGraph has no indexed symbols, so used direct reads. Next add a Rust regression and skip rows with no generated forms.
