# Testing

## Canonical local verification

```bash
python scripts/harness.py
python -m unittest discover -s tests -v
```

## Current test scope

This template tests only the harness itself. Add your stack-specific tests and verification commands (e.g., `pytest`, `npm test`, `go test`, `dotnet test`, `cargo test`) as implementation emerges.

## Maturity trigger

- OSPS Level 2: automated tests must be run by CI before a change is accepted when required by the applicable control.
- OSPS Level 3: documentation must explain when/how tests run, and material changes must add or update tests according to documented policy.

The harness does not claim that a repository is at Level 2/3 merely because this file exists.
