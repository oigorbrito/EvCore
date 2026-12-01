# Evidence-Driven Repository Template

This repository is a **starter harness**, not a claim of maturity or compliance.

Its goal is to start any new repository (regardless of language or stack) with:

- versioned engineering instructions and evidence rules;
- a minimal executable verification command;
- machine-readable project state;
- explicit maturity/release triggers;
- fail-closed reporting (`PASS`, `GAP`, `UNKNOWN_EXTERNAL`, `NOT_APPLICABLE`);
- a clear path to stronger controls as externally defined requirements become applicable.

## Canonical verification

```bash
python scripts/harness.py
python -m unittest discover -s tests -v
```

## First-use checklist

Run the interactive bootstrap script:

```bash
python scripts/bootstrap.py
```

Or complete these steps manually:
1. Replace the project name and purpose below.
2. Choose a real license and save it as `LICENSE` (see `LICENSE-SELECT.md`).
3. Update `policy/project-state.json` with observable facts only.
4. Implement the project (e.g., in `src/`, `app/`, or `lib/`) and stack-specific tests (in `tests/` or equivalent).
5. Configure GitHub Repository Rules / branch protection outside the repository.
6. Enable OpenSSF Scorecard using `.github/workflows/scorecard.yml.example` after pinning every action to an exact commit SHA.

## Project purpose

**STATUS: UNDEFINED**

Describe the project here before implementation is considered established.

## Basic usage

**STATUS: NOT_RELEASED**

Before the first official release, replace this section with installation, configuration, and basic usage instructions.

## Defect reporting

Use GitHub Issues for non-sensitive defects. Security vulnerabilities must follow `SECURITY.md`.

## Maturity semantics

`product_stage` in `policy/project-state.json` is informational only. Terms like `MVP` are **not** treated as proof of an OpenSSF maturity level.

The normative security maturity target is `osps_target_level`, and every promotion must be backed by observable evidence. See `docs/MATURITY.md`.

---

<details>
<summary>Versão resumida em Português (PT-BR)</summary>

Este repositório é um **harness inicial** agnóstico de stack, não uma afirmação de maturidade ou conformidade.

- **Verificação canônica:** `python scripts/harness.py` e `python -m unittest discover -s tests -v`
- **Setup inicial:** `python scripts/bootstrap.py`
- **Regra de evidência:** `IMPLEMENTED != EXECUTED, EXECUTED != VERIFIED` (consulte `AGENTS.md`).
- **Estados:** `PASS`, `GAP`, `UNKNOWN_EXTERNAL`, `NOT_APPLICABLE`.
- **Maturidade:** `product_stage` é apenas descritivo; o alvo normativo é `osps_target_level` em `policy/project-state.json` (consulte `docs/MATURITY.md`).

</details>
