# Agent Instructions

These instructions are a repository adapter built on externally defined controls. They are **not themselves an OpenSSF, NIST, or DORA requirement**.

> **Core Evidence Rule:**
> **IMPLEMENTED != EXECUTED, EXECUTED != VERIFIED**
> No agent should assume something works or is compliant merely because code was written. Observable, executable evidence is the only accepted criterion.

Before modifying code or documentation:

1. Read `policy/project-state.json`, `docs/MATURITY.md`, `docs/ARCHITECTURE.md`, and `docs/TESTING.md`.
2. Run `python scripts/harness.py` before claiming the repository is ready.
3. Never convert missing, stale, inaccessible, or unexecuted evidence into `PASS`.
4. Use these exact meanings for findings:
   - `PASS`: evidence was found or executed and satisfies the local check.
   - `GAP`: an applicable local requirement is not satisfied.
   - `UNKNOWN_EXTERNAL`: the requirement depends on repository/platform state that this harness cannot prove locally.
   - `NOT_APPLICABLE`: the documented trigger is not currently true.
5. Product labels such as `prototype`, `MVP`, or `production` are descriptive only. They do not promote OSPS maturity.
6. If a release is observed (state file or Git tag), run release-conditioned checks and report every newly applicable gap.
7. If maintainer count or user population changes materially, signal `MATURITY_REASSESSMENT_REQUIRED`; never silently promote the target level.
8. Do not add any security, release, architecture, or compliance claim without versioned or externally verifiable supporting evidence.
9. Prefer the smallest change that closes a documented gap. Do not add controls for appearance only.
10. After material project changes, rerun the harness and tests.
