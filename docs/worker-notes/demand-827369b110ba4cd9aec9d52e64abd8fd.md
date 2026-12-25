Plan: check go/ada/wasm/excel for histogram fns; add ports + tests + docs. Start by survey.
Survey: Go (go/histogram.go + histogram_test.go replay), wasm (verify.js + fixture_results.rs replay) and excel (functions.ts + replay.test.ts) already have all 3 functions. Ada lacks them. Adding Merge_Histograms, Histogram_Total, Error_Quantile to ada + replay test of tests/data/histogram_merge.tsv, then docs/CHANGELOG.
Done: Ada impl+tests pass (20/20), docs/ada.md + CHANGELOG updated, check_pages ok.
