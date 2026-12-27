# worker notes demand-7cb20c071a5e4ae2b9c29ea58bb785b9
Plan: add pyright --verifytypes step to tools/gate.sh; fix typing gaps in python/ package (pyrmathverify) without behaviour change.
Why: py.typed promises complete types; 11 of 156 public names incomplete.
- edited _errors.py (class annotations), _types.py (Class explicit IntEnum), gate.sh (pyright step after pytest).
- python tests 4702 pass; pyright verifytypes 100%, exit 0. next: run gate.
