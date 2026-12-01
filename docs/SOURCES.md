# External Sources

This template intentionally separates **source requirements** from **repository adapters**.

## OpenSSF OSPS Baseline

- Baseline currently used by this template: v2026.08.28
- https://baseline.openssf.org/versions/2026-08-28
- https://baseline.openssf.org/

Used for: maturity levels; contribution guidance; license location; dependency transparency; automated testing; release-conditioned documentation; SBOM/SCA/SAST controls; and level distinctions.

## OpenSSF Scorecard

- https://github.com/ossf/scorecard
- https://github.com/ossf/scorecard-action

Used for: recurring automated evaluation of repository security health. The provided workflow is an example and must be pinned/configured before being enabled.

## NIST SSDF

- https://csrc.nist.gov/projects/ssdf

Used for: secure software development practices organized around preparing the organization, protecting software, producing well-secured software, and responding to vulnerabilities. This template does not claim NIST compliance.

## DORA

- https://dora.dev/capabilities/version-control/
- https://dora.dev/capabilities/continuous-integration/
- https://dora.dev/capabilities/continuous-delivery/

Used for: empirical support for comprehensive version control, automated build/test feedback, CI, continuous testing, and versioning of automation/configuration/AI artifacts.

## GitHub

- https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-template-repository
- https://docs.github.com/en/copilot/reference/custom-instructions-support

Used for: template repository mechanics and recognized locations for Copilot/agent instructions.

## Repository-specific adapters (not external requirements)

The following are implementation choices made solely to operationalize the external material:

- `policy/project-state.json`
- `scripts/harness.py`
- result labels `PASS`, `GAP`, `UNKNOWN_EXTERNAL`, `NOT_APPLICABLE`
- `MATURITY_REASSESSMENT_REQUIRED`
- using `AGENTS.md` to instruct agents to run the harness
- the custom `evidence-reviewer` agent profile

These adapters must not be cited as if OpenSSF, NIST, DORA, or GitHub dictated their exact names or formats.
