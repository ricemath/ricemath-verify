Plan: cobol/ with copybooks over capi header, test programs replaying fixture results (from wasm example fixture_results), README user page, gate step, check_pages entry.
Why: owner request; acceptance = every callable function tested, rejection -> status, GATE GREEN.
Note: scope lists docs/pages; fixtures/tools untouched except gate.sh and check_pages.py.
- tested: cobc 3.2 passes COMP-1 BY VALUE wrongly (promoted to double); fix: float bits in low half of a COMP-2. Callbacks work. Next: copybooks + replay.cob.
