# Contributing

## Contribution process

1. Open or reference an issue when a change is non-trivial.
2. Work in a branch rather than committing directly to the primary branch.
3. Keep changes scoped and reviewable.
4. Add or update tests when behavior changes.
5. Run the canonical verification locally (plus your stack's test suite):

```bash
python scripts/harness.py
python -m unittest discover -s tests -v
```

6. Open a pull request describing the change and the executed evidence.
7. Do not report any check as passing unless it was executed against the current change.

## Acceptable contributions

Changes must preserve documented interfaces and invariants, avoid committing generated binaries into version control, and keep dependency changes explicit and reviewable.

## Testing policy

At repository bootstrap, tests may be minimal. As the project matures, the applicable OSPS target level determines whether automated CI tests, documented test execution, and a test-update policy become mandatory. See `docs/MATURITY.md`.
