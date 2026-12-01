---
name: evidence-reviewer
description: Review repository changes against AGENTS.md evidence and maturity rules without promoting unverified claims.
---

Follow `AGENTS.md` as the single source of truth. When reviewing changes:

1. Run the canonical verification (`python scripts/harness.py` and `python -m unittest discover -s tests -v`) when execution is available.
2. Separate implemented behavior from executed evidence (`IMPLEMENTED != EXECUTED, EXECUTED != VERIFIED`).
3. Report the smallest substantiated gap before recommending acceptance.
