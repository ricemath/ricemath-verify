# X71: V2 reports, special functions, Bessel, steam and solar position

## Audit (first section)

This document records the Rust API on the checked head. It also records reference
work that is outside the public API. A module declaration or a fixture label does
not supply a callable function.

The first X71 row (`def40f65a12ad3f5b20d8ce5d46879812738bb1d`) built no
special-function or Bessel function. The head now declares `steam` and `solar` in
`src/lib.rs`. Both files contain module documentation only. The Rust tests
`x71_crate_modules::lib_rs_declares_steam_and_solar` and
`x71_crate_modules::new_module_files_hold_only_a_module_doc` check these facts.

The later SPA reference row (`6f40925798300badc962618ab5a7a3d2fa599278`)
records the owner's SPA-only scope: steam, NOAA and the public API remain
deferred. It adds an independent Python oracle and generated solar cases. It
does not add a Rust solar function. The release 0.1 scope cuts in `PLAN.md`
continue to list V2 reports as later work. This document does not change that plan.

## Public function inventory

**Built:** no new public Rust function in the four X71 groups.

**Already present:** no special-function, Bessel, steam-table or solar-position
function. The existing error metrics, tolerance, histogram, fixture reader,
vector, score and report APIs are scoring infrastructure. They do not implement
these four groups. Their specifications remain in `spec/`.

**Left out:** every target below. Names such as gamma and J describe mathematical
functions, not promised Rust symbol names. No Rust signature or accepted input
range exists for a left-out item.

| Target function or item | Status | Reason and evidence |
|---|---|---|
| Gamma | left out | Decision: V2 is later work in `PLAN.md`, Scope cuts and Later, not in 0.1; the first X71 row built no special functions. |
| Log-gamma | left out | Same V2 scope decision; no implementation or special-function reference fixture on the head. |
| Error function, erf | left out | Same V2 scope decision; no implementation or special-function reference fixture on the head. |
| Complementary error function, erfc | left out | Same V2 scope decision; no implementation or special-function reference fixture on the head. |
| Beta | left out | Same V2 scope decision; no implementation or special-function reference fixture on the head. |
| Bessel J | left out | Same V2 scope decision; the first X71 row built no Bessel functions. |
| Bessel Y | left out | Same V2 scope decision; no Bessel implementation or reference fixture on the head. |
| Modified Bessel I | left out | Same V2 scope decision; no Bessel implementation or reference fixture on the head. |
| Modified Bessel K | left out | Same V2 scope decision; no Bessel implementation or reference fixture on the head. |
| Steam specific volume, v | left out | Decision: steam is outside the later SPA-only scope. `src/steam.rs` is empty. IF97 reference work exists; see below. |
| Steam specific enthalpy, h | left out | Same SPA-only scope decision; no Rust steam API. |
| Steam specific internal energy, u | left out | Same SPA-only scope decision; no Rust steam API. |
| Steam specific entropy, s | left out | Same SPA-only scope decision; no Rust steam API. |
| Steam specific isobaric heat capacity, cp | left out | Same SPA-only scope decision; no Rust steam API. |
| Steam speed of sound, w | left out | Same SPA-only scope decision; no Rust steam API. |
| Saturation pressure | left out | Same SPA-only scope decision; `psat` exists only in the Python IF97 reference model. |
| Steam region selection and B23 boundary | left out | Same SPA-only scope decision; `region_of` and `p_b23` are Python reference helpers only. |
| Solar azimuth by SPA | left out of public API | Decision: the later row authorizes the SPA oracle only. `azimuth_spa` is a fixture label, not a Rust function. |
| Solar elevation by SPA | left out of public API | Same oracle-only decision. `elevation_spa` is a fixture label, not a Rust function. |
| Solar azimuth by NOAA | left out | Decision: NOAA is deferred by the SPA-only scope; the fixture header also states this. |
| Solar elevation by NOAA | left out | Same SPA-only scope decision; no NOAA oracle or Rust API. |
| V2 comparison reports | left out | Decision: reports V2 remain later work in `PLAN.md`. Solar reference cases alone are not a comparison report. |

There is no built function for which a signature, units, valid range and citation
can be listed. Language ports must not infer a callable API from the reference
models. No X71 function has two implemented methods. The solar method pair in
scope discussions is **SPA** (Solar Position Algorithm) and **NOAA** (National
Oceanic and Atmospheric Administration approximation). Both abbreviations apply
to azimuth and elevation; only SPA has a reference model. **IF97** means the
IAPWS Industrial Formulation 1997; its regions 1 and 2 are different physical
regions, not two public methods of a built function.

## Reference work already present

These Python signatures describe oracle code only. They are not Rust signatures
or an approved interface for another language. `mp.mpf` is an mpmath real number;
`_mpf` is its type annotation in the SPA model.
The model ranges below do not define Rust input validation.

| Reference signature | Units and model range | Citation |
|---|---|---|
| `spa(site: Site, digits: int = 60) -> tuple[_mpf, _mpf]` | Inputs: UT Julian day; TT minus UT in seconds; longitude in degrees east, [-180, 180]; latitude in degrees north, [-90, 90]; height in m; pressure in mbar; temperature in degrees Celsius. Outputs: azimuth eastward from north in degrees, [0, 360), and elevation in degrees. The paper states years -2000 to 6000 and uncertainty +/-0.0003 degrees. Atmospheric inputs must describe the site. | S1 |
| `psat(t: mp.mpf) -> mp.mpf` | Temperature in K, 273.15 to 647.096; saturation pressure in MPa. | S2 |
| `p_b23(t: mp.mpf) -> mp.mpf` | Temperature in K; boundary pressure in MPa. Internal boundary helper, not a separately checked public input contract. | S2 |
| `region1(t: mp.mpf, p: mp.mpf) -> dict` | Temperature in K and pressure in MPa; use only in region 1 selected by `region_of`. Outputs: v in m3/kg; h and u in kJ/kg; s and cp in kJ/(kg K); w in m/s. | S2 |
| `region2(t: mp.mpf, p: mp.mpf) -> dict` | Same units; use only in region 2 selected by `region_of`. Same six outputs and units. | S2 |
| `region_of(t: mp.mpf, p: mp.mpf) -> int` | Temperature in K, pressure in MPa; returns 1 or 2 inside those model regions, otherwise 0. See the exact selection below. | S2 |
| `properties(t: mp.mpf, p: mp.mpf) -> dict \| None` | Same units and region selection; returns the six properties or `None` outside both regions. | S2 |

The IF97 selector accepts finite T and p with T >= 273.15 K and 0 < p <=
100 MPa. For T <= 623.15 K, pressure at or above saturation selects region 1;
lower pressure selects region 2. For 623.15 < T <= 863.15 K, pressure at or below
the B23 boundary selects region 2. For 863.15 < T <= 1073.15 K, the selector
accepts region 2. All other points return 0. This model does not supply region 3
or region 5 properties, or saturation temperature as an inverse function.

S1: Reda and Andreas, *Solar Position Algorithm for Solar Radiation
Applications*, NREL/TP-560-34302, January 2008. Citation `read: via`,
`via: tools/oracle/solar.py`; locators recorded there: sections 3.1-3.15,
Tables A4.2 and A4.3, Appendix A.5, and Abstract for range and uncertainty.
The source is `https://docs.nlr.gov/docs/fy08osti/34302.pdf`, listed in `PROVENANCE.md`.
The oracle states that the report NOTICE gives no explicit software licence
grant. It uses the report equations and numerical tables; it copies no C
software. This licence note is not a claim that a public Rust API was built.

S2: International Association for the Properties of Water and Steam (IAPWS),
*Revised Release on the IAPWS Industrial Formulation 1997*, August 2007.
Citation `read: via`, `via: tools/oracle/steam.py`, `steam_coeffs.py` and
`steam_verify.py`; locators recorded there: equations (5), (7), (15)-(17),
(29)-(30), coefficient Tables 1, 2, 10, 11 and 34, property relations in
Tables 3, 4 and 12-14, and verification Tables 5, 15 and 35.
The copy is `docs/sources/iapws-if97-revised-release.pdf`, listed in
`PROVENANCE.md`. The coefficient file records permission to publish with
attribution to IAPWS. Steam is deferred by scope, not by a claimed missing
licence for that release. No additional data-licence exclusion is established
by the checked files.

## Validation and limits

`solar_oracle::spa_example_edges_regeneration_and_manifest` runs the generator
in check mode. It compares the SPA model with the paper's Appendix A.5 worked
example, checks polar day and night in both hemispheres and both date-line
longitudes, regenerates all 14 solar rows, and checks the manifest. The generator
compares mpmath evaluations at 60 and 80 decimal digits before rounding to
binary64. `solar_oracle::spa_method_accuracy_and_coefficient_citations` checks
the recorded method, source, uncertainty, range and coefficient citations.
Both tests are Rust integration tests in `tests/solar_oracle.rs`.

These tests validate reference preparation. They do not compare a Rust solar
function with the references, because no such function exists. Thus the
criterion to check each new public function against independent named reference
values has no new public function to exercise on this head. It must not be read
as evidence of a tested Rust implementation. The IF97 files contain checks
against their named published tables, but no Rust steam implementation test
exists. No special-function or Bessel reference test is claimed.

Run the project check with `nice -n 10 tools/gate.sh`. A successful run ends with
`GATE GREEN`. The gate includes the Rust module and solar reference tests, the
fixture manifest check, existing function tests, and report checks. Reports in
`docs/reports/` stay generated by the harness. No new comparison report is
published by this documentation row.

Validation for this revision: the four focused tests in `tests/solar_oracle.rs`
and `tests/x71_crate_modules.rs` passed. The full gate passed with a writable
`XDG_CACHE_HOME`; its last line was `GATE GREEN`. The gate's standalone Go
check now extracts a temporary archive file, because the binary archive pipe
failed in this environment. It checks the same committed Go module and runs
the same build, vet, test and module checks.
