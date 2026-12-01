<div align="center">

# EvCore

**A small, fast coding agent for your terminal, built on an embeddable Rust agent harness.**

One terminal binary. One process. Any model.

[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](rust-toolchain.toml)

[Install](#install) · [Quick start](#quick-start) · [Embed the harness](#embed-the-harness) · [Contributing](#contributing)

</div>

> **Origin.** EvCore is a terminal coding agent built on the Orca Harness
> kernel. Its baseline is [Orca Harness](https://github.com/okikorg/orca-harness)
> commit `2a9fd399cfbbaad773e3cbed92bb6e24d7561f01` (tree
> `9c35d0dd0d7e0f226063f16dd80161e231628e2b`); see [PROVENANCE.md](PROVENANCE.md).
> EvCore has its own public identity: the welcome card, prompts and CLI guidance
> say EvCore, and the `evcore` executable is built alongside the `orcacode`
> compatibility binary. Crate names, `ORCA_*` variables, configuration and
> session paths, credentials, APIs and authentication are unchanged.
>
> The upstream updater is disabled, and EvCore has no release channel yet, so
> nothing is published. Build from source. Sections that link to the Orca
> Harness or Orcacode installers, releases, field manual, screenshots or
> benchmark figures are upstream reference material, not EvCore releases or
> EvCore measurements. The upstream license and notices are retained in
> [LICENSE](LICENSE) and [NOTICE](NOTICE).

## What it is

<div align="center">

<table>
  <tr>
    <td width="50%"><img src="docs/assets/screenshots/welcome.png" alt="Orcacode welcome screen showing version, model and workspace"></td>
    <td width="50%"><img src="docs/assets/screenshots/working.png" alt="Orcacode mid-run, with parallel search and read tool calls grouped in an activity rail"></td>
  </tr>
  <tr>
    <td align="center">Start in any repo, on any provider</td>
    <td align="center">Tool calls fan out in parallel and group per turn</td>
  </tr>
  <tr>
    <td colspan="2"><img src="docs/assets/screenshots/answer.png" alt="Orcacode in plan mode: a question, the parallel tool calls it ran, and a three-point answer citing the files it read"></td>
  </tr>
  <tr>
    <td colspan="2" align="center">Answers cite the files they read</td>
  </tr>
</table>

</div>

EvCore is a terminal coding agent. It reads your repo, runs commands, edits
files, and delegates work to parallel subagents, and it asks before any of
that touches your machine. You can sign in with ChatGPT, use an API key, or
point it at a local model.

Underneath is **Orca Harness**, a minimal agent execution kernel. The loop is
small and fast: it fans out 100 parallel tool calls in well under a
millisecond. Everything else (memory, MCP, policy, retries, sessions) plugs in
as an extension. EvCore is one host built on it, and you can build your own
through the Rust SDK.

> **The loop is sacred. Everything around it is extensible.**

## Why EvCore

- **Tiny and native.** A single static binary with no Node, Python or Bun
  runtime to install. The upstream host idled at about 26 MB; see the
  [upstream comparison](#footprint).
- **You approve what runs.** Gated tools ask first. Plan mode is read-only; any shell command there asks every time.
  Orchestrate mode delegates. Auto mode reviews only the risky calls. Yolo
  mode is loud about being yolo.
- **Parallel by design.** Subagents run in the background on their own
  models and providers. Sidekicks keep their context across follow-up tasks.
  Workflows run staged fan-out.
- **Bring any model.** Local OpenAI-compatible servers (Ollama by default),
  OpenAI, a ChatGPT subscription through OpenAI Codex, native Anthropic,
  OpenRouter, Vercel AI Gateway and CheaperInference.
- **Extensible without forking.** MCP servers, Agent Skills, Agent Plugins
  with lifecycle hooks, and project `AGENTS.md` instructions.
- **Scriptable.** Headless `-p` runs and NDJSON event streams for CI.

## Install

EvCore has no published release yet, and its installers and update channel
are not configured. Build it from source with Rust stable (selected by
`rust-toolchain.toml`):

```sh
git clone https://github.com/oigorbrito/EvCore
cd EvCore
cargo build --release -p orcacode
./target/release/evcore --help
```

The build produces two executables from the same crate: `evcore`, the EvCore
entry point, and `orcacode`, kept for compatibility. `evcore update` and
`orcacode update` exit with an error, because the upstream updater is disabled.

The upstream installers (`orcapods.ai/orcacode.sh` and `orcacode.ps1`) install
upstream Orcacode, not EvCore, so do not use them for EvCore.

## Quick start

Run it from the repository you want it to work in:

```sh
cd your-repo
evcore --plan        # read-only first session: it explores and proposes, never edits
```

Pick a model:

| Provider             | How                                                                            |
| :------------------- | :----------------------------------------------------------------------------- |
| ChatGPT subscription | run `evcore`, type `/provider`, pick `openai-codex`, complete the device login |
| OpenAI API           | set `OPENAI_API_KEY`                                                           |
| Anthropic            | set `ANTHROPIC_API_KEY` and pass `--anthropic`                                  |
| OpenRouter           | set `OPENROUTER_API_KEY` and pass `--openrouter`                               |
| Local, no key        | with nothing set it talks to Ollama at `http://localhost:11434/v1`              |

Then ask for something:

```text
› Read the README and explain how this project is structured.
```

Drop `--plan` when you want it to act. Gated calls such as shell, write and
edit pause for you: `y` allows once, `a` allows for the session, `A` saves the
grant for this workspace, and `n` denies. Switch modes live with `/mode`.

Run a prompt unattended, for scripts and CI:

```sh
evcore -p "Summarize the failing tests"            # transcript to the terminal
evcore --json -p "Summarize the failing tests"     # one NDJSON event per line
evcore --bare --no-session -p "List the files here" # read-only tools, no extras
```

The [start guide](https://orcapods.ai/orcacode/docs/#start) goes from here to
a full multi-provider setup in three steps.

## Features

| Area            | What you get                                                                                                                                  | Docs                                                                                                                                         |
| :-------------- | :-------------------------------------------------------------------------------------------------------------------------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------- |
| Modes           | `normal`, `plan` (read-only; plans go to `docs/plan/`), `orchestrate` (delegation-first), `auto` (reviews only risky calls), `yolo`           | [Plan](https://orcapods.ai/orcacode/docs/#plan-mode) · [Orchestrate](https://orcapods.ai/orcacode/docs/#orchestrate-mode) · [Auto](https://orcapods.ai/orcacode/docs/#auto-mode) |
| Subagents       | Background workers routed across `local`, `fast`, `mid` and `frontier` tiers on any provider, with depth, step and timeout budgets             | [Subagents](https://orcapods.ai/orcacode/docs/#subagents)                                                                                     |
| Sidekicks       | Session-long workers that keep their context between follow-up tasks: `/sidekick <task>`, `/sidekick stop`                                   | [Sidekicks](https://orcapods.ai/orcacode/docs/#subagents/sidekicks)                                                                           |
| Tools           | Shell, background processes, persistent Python and Bun REPLs, workspace-rooted file tools with read-before-write, patches, web      | [Tools](https://orcapods.ai/orcacode/docs/#tools)                                                                                             |
| Sessions        | Recorded per workspace; `--continue`, `--resume`, `/rewind`, `/fork`, `/clear`                                                                | [Sessions](https://orcapods.ai/orcacode/docs/#sessions)                                                                                       |
| Memory          | One local SQLite FTS5 store; the model proposes records, you approve them, and they are recalled automatically                               | [Memory](https://orcapods.ai/orcacode/docs/#memory)                                                                                           |
| MCP             | Stdio servers with lazy tool schemas, so a large catalog costs nothing until a tool is used                                                  | [MCP](https://orcapods.ai/orcacode/docs/#mcp)                                                                                                 |
| Skills & plugins | Agent Skills, Agent Plugins 1.0 packages, and lifecycle hooks that can deny or rewrite tool calls                                           | [Skills](https://orcapods.ai/orcacode/docs/#skills) · [Plugins](https://orcapods.ai/orcacode/docs/#plugins)                                   |
| Headless        | `-p`, `--json` NDJSON events, `--bare`, `--tools` allowlists, `--auto-approve`                                                                | [Headless](https://orcapods.ai/orcacode/docs/#headless)                                                                                       |

## Embed the harness

EvCore is one host on the Orca Harness kernel, and the same kernel is a
library. `orca-harness-sdk` composes models, tools, sessions, memory, skills,
MCP, subagents and workflows behind one dependency. It isn't on crates.io yet.
The example below is the upstream one, pinned to an upstream tag; inside this
repository, depend on `crates/sdk` by path instead:

```toml
[dependencies]
orca-harness-sdk = { git = "https://github.com/okikorg/orca-harness", tag = "orcacode-v0.7.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

```rust
use orca_harness_sdk::{Harness, OpenAiModel, ToolPreset};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = OpenAiModel::new("gpt-4o-mini").api_key(std::env::var("OPENAI_API_KEY")?);

    let harness = Harness::builder().workspace(std::env::current_dir()?).build()?;
    let agent = harness
        .agent(model)
        .system_prompt("Be concise. Inspect before changing files.")
        .tools(ToolPreset::ReadOnly)
        .build()?;

    let session = agent.new_session().ephemeral().open()?;
    let result = session.run("Summarize this workspace").await?;
    println!("{}", result.text);
    Ok(())
}
```

See the [SDK guide](https://orcapods.ai/orcacode/docs/#sdk) and
[`crates/sdk`](crates/sdk) for sessions, custom tools, event streams and
background work.

### Architecture

```text
         AROUND THE HARNESS
┌────────────────────────────────────┐
│  scheduling  sessions  isolation   │
│  persistence  networking  scaling  │
└─────────────────┬──────────────────┘
                  ▼
┌────────────────────────────────────┐
│            ORCA HARNESS            │
│  Agent → Loop → Dispatcher → Tool  │
│                 ↕                  │
│             Extensions             │
└────────────────────────────────────┘
```

The harness owns agent configuration, context, model invocation, the loop,
tool dispatch, concurrent execution, cancellation, deadlines, limits,
call/result pairing, deterministic ordering and the extension lifecycle.
Distributed scheduling, durable storage, isolation and fleet management belong
to whatever system embeds it.

A tool classifies each call, and the dispatcher schedules the batch
accordingly:

| Class                | Behavior                                                                                        |
| :------------------- | :---------------------------------------------------------------------------------------------- |
| `Parallel` (default) | runs alongside anything                                                                         |
| `Serial`             | exclusive; nothing else runs while it does                                                      |
| `Keyed(key)`         | calls sharing a key run in call order, unrelated calls continue (writes key on the target path) |
| `Keys(keys)`         | like `Keyed`, holding several keys at once (a rename touching two paths)                        |

Whatever order tools finish in, the model sees results in the original call
order with call ids paired. `Limits::max_parallel_tools` can cap the width.
The `shell` tool runs on the host by default, or on another machine or
container through an `Executor` (`Executor::ssh("user@host")`,
`Executor::docker_exec("ctr")`).

| Crate                       | Role                                                                            |
| :-------------------------- | :------------------------------------------------------------------------------ |
| `crates/harness-core`       | agent loop, model and tool contracts, dispatcher, limits, test doubles          |
| `crates/model-providers`    | OpenAI-compatible, Codex, Anthropic, OpenRouter, Vercel and CheaperInference adapters |
| `crates/provider-auth`      | provider-neutral credential contracts                                           |
| `crates/tools`              | shell, processes, files, Python and Bun compute, subagents, workflows     |
| `crates/tool-extensions`    | MCP, skills and web integrations                                                |
| `crates/extensions`         | events, policy, memory, compaction, truncation, retry, usage, sessions          |
| `crates/harness-dag`        | validated DAG workflows with dynamic map expansion                              |
| `crates/sdk`                | the high-level Rust facade                                                      |
| `crates/cli`                | `evcore` and `orcacode`, the terminal host                                                   |

[`docs/crate-diagram.md`](docs/crate-diagram.md) has the dependency graph and
[`docs/design.html`](docs/design.html) walks through the design.

## Performance

The figures below are upstream Orcacode 0.7.0 measurements from Orca Harness.
They were not measured for EvCore and do not describe an EvCore build.

<div align="center">

<table>
  <tr>
    <td width="50%"><img src="docs/assets/benchmarks/cold-start.png" alt="Orcacode 0.7.0 cold start, mean of 100 runs on an Apple M4 Pro: the OS starting any process 0.85 ms, printing the help screen 2.75 ms, ready for a prompt 4.13 ms, opening a new session 4.24 ms, loading 64 skills 5.76 ms, resuming 2,000 messages 4.57 ms"></td>
    <td width="50%"><img src="docs/assets/benchmarks/footprint.png" alt="Shipped size and idle memory for eight coding agents: Orcacode 6.5 MB and 26 MB, fx 6.4 and 21, pi 131 and 211, grok 134.3 and 90, Claude Code 256.9 and 456, prime-agent 265 and 400, Codex 277.7 and 340, omp 296 and 406"></td>
  </tr>
  <tr>
    <td align="center">Ready for a prompt in 4.13 ms</td>
    <td align="center">6.5 MB on disk, about 26 MB idle</td>
  </tr>
</table>

</div>

| Measure                                   | Orcacode 0.7.0 | Details                                 |
| :---------------------------------------- | -------------: | :-------------------------------------- |
| Cold start, ready for a prompt            |        4.13 ms | [Startup](#startup)                     |
| Binary size, macOS arm64                  |         6.5 MB | [Footprint](#footprint)                 |
| Idle memory                               |         ~26 MB | [Footprint](#footprint)                 |
| 100-call tool fan-out, p99                |         288 µs | [Kernel dispatch](#kernel-dispatch)     |
| Live tasks correct, Haiku 4.5               |          42/48 | [Harness comparison](#harness-comparison) |

### Startup

Mean of 100 launches after 10 warmups, v0.7.0 release build on an Apple M4 Pro
(macOS arm64), measured 2026-09-24 with isolated config, workspace and skill
fixtures. With `ORCA_BENCH=1` the process exits as soon as the host and agent
are ready to take a prompt, before the terminal UI draws or any model request.
These are fresh process launches with warm OS caches, not launches after a
reboot.

| Launch                               |    Mean | Above the process floor |
| :----------------------------------- | ------: | ----------------------: |
| Process floor (`/usr/bin/true`)      | 0.85 ms |                       — |
| `orcacode --help`                    | 2.75 ms |                 1.90 ms |
| **Ready for a prompt**               | **4.13 ms** (σ 0.3 ms) |   **3.28 ms** |
| Ready, creating a new session        | 4.24 ms |                 3.39 ms |
| Ready, with 64 skills installed      | 5.76 ms |                 4.91 ms |
| Ready, resuming 2,000 messages       | 4.57 ms |                 3.72 ms |

Reproduce with `./benchmarks/startup/run.sh`; results go to
`benchmarks/results/startup/`. CI enforces startup budgets on Linux; numbers
from other machines differ, so compare runs from one machine only.

### Kernel dispatch

The overhead between a model emitting tool calls and those tools doing work,
with no-op tools on a 4-core Linux box (release build, tokio multi-thread):

| Tool calls                 |    p50 |    p99 |    target |
| :------------------------- | -----: | -----: | --------: |
| 1 call, dispatch           | 0.4 µs | 0.6 µs |   < 10 µs |
| 10 calls, fan-out          |  60 µs | 121 µs | < ~100 µs |
| 100 calls, fan-out         | 148 µs | 288 µs |    < 1 ms |
| 100 calls, full round-trip | 183 µs | 326 µs |    < 1 ms |

With real tools, 64 `shell` subprocesses of 20 ms each finish in 66 ms instead
of 1.28 s serially: for latency-bound tools the harness turns
`sum(latencies)` into `max(latency)`. Reproduce with
`cargo run --release --example fanout_probe -- 100 300` and
`./benchmarks/kernel/run.sh`; the
[benchmarks page](https://orcapods.ai/orcacode/docs/#benchmarks) has the
method.

### Footprint

The core CLI with no MCP servers, idle in a live session, all on the same
Apple Silicon Mac. Idle memory is RSS summed over the process tree with `ps`
after about 10 s. Orcacode 0.7.0 was measured on 2026-09-24; the other rows on
2026-08-22 (memory) and 2026-08-27 (size). 1 MB = 1,000,000 bytes. Rows follow
the chart above, smallest download first.

| CLI (version)                                  |          Shipped size |   Idle RSS | Processes     |
| :--------------------------------------------- | --------------------: | ---------: | :------------ |
| **Orcacode 0.7.0**                             |            **6.5 MB** | **~26 MB** | **1**         |
| fx 0.0.5                                       |                6.4 MB |     ~21 MB | not recorded  |
| `pi` 0.84.2                                    |        131 MB install |    ~211 MB | 1 + node      |
| Grok Build 1.0.5                               |              134.3 MB |     ~90 MB | 1             |
| Claude Code 2.1.220                            |              256.9 MB |    ~456 MB | 1             |
| `prime-agent` 0.7.4                            |        265 MB install |    ~400 MB | 1 + node + py |
| Codex 0.149.0-alpha.4.1 (bundled with ChatGPT) | 277.7 MB (220.5 + 57.2 host) | ~340 MB | up to 3 |
| `omp` 17.4.2                                   | 296 MB (233 + 63 bun) |    ~406 MB | 1 + bun       |

### Harness comparison

The latest Orcacode against three other coding agents, all measured in one run
on 2026-09-26. Each runs headless against the same 16 synthetic repository
tasks (14 read, 2 edit) with `anthropic/claude-haiku-4.5` through OpenRouter at
low reasoning effort: 3 repetitions per task, so 48 attempts per harness. Every
attempt gets a fresh copy of the fixture and isolated harness state, and the
execution order rotates. Answers are scored by exact match, and edits are
checked against the files the task allows. Bold marks the best value in each
column.

| Harness                    |   Correct | Timeouts | Median time | Median TTFT | First event | Total tokens |   Turns |      Cost |
| :------------------------- | --------: | -------: | ----------: | ----------: | ----------: | -----------: | ------: | --------: |
| **Orcacode 0.7.0**         | **42/48** |    **0** |  **4.45 s** |  **1.10 s** |   **10.5 ms** |     **384k** |     175 | **$0.44** |
| Oh My Pi (`omp`) 18.0.3    |     41/48 |    **0** |      5.53 s |      1.63 s |      472 ms |         877k | **143** |     $0.84 |
| Pi 0.85.1                  |     41/48 |        3 |      6.18 s |      1.25 s |      181 ms |         779k |     208 |     $0.67 |
| Claude Code 2.1.280        |     30/48 |        7 |      7.08 s |      1.17 s |      139 ms |       1,856k |     496 |     $1.33 |

- **Median time:** process start to exit, median over all 48 attempts.
- **Median TTFT:** process start to the first token the model generates.
- **First event:** process start to the harness's first streamed event,
  measured inside the live run. It is not the same measurement as the
  4.13 ms cold start above.
- **Cost:** Haiku 4.5 list prices applied to the reported token classes; a
  comparison, not an invoice.
- **Noise:** with three repetitions, time gaps of a few hundred milliseconds
  are within noise; the accuracy, token and turn gaps are more stable.
  Provider latency also moves between days, so compare harnesses within one
  run only.

The full per-task results are in the
[report](benchmarks/results/harness-comparison/20260926T131127Z/report.html);
method and parity notes are in
[`benchmarks/harness-comparison/`](benchmarks/harness-comparison/README.md).
Reproduce with `python3 benchmarks/harness-comparison/run.py --harness all`.

## Develop

```sh
cargo test --workspace                          # unit and integration tests, no network
cargo clippy --workspace --all-targets
cargo run --example fake_llm                    # end-to-end run with a scripted model
cargo run -p orca-harness-sdk --example host_assembly
cargo bench                                     # dispatch, fan-out and extension overhead
./benchmarks/kernel/run.sh                      # dispatch probes, budget-checked
./benchmarks/startup/run.sh                     # cold start, budget-checked
```

Tests drive the kernel through `testing::ScriptedModel`, a fake LLM that
replays scripted responses. Barrier tests prove real overlap, probes assert
per-key serialization and the parallelism high-water mark, and
cancellation tests prove propagation into in-flight fan-out.

## Contributing

Contributions are welcome: bug reports, docs fixes, new providers, tools and
extensions.

1. Open an [issue](https://github.com/oigorbrito/EvCore/issues) to report a
   bug or discuss a change before you build it.
2. Fork, branch, and keep the change focused. Match the surrounding code and
   add tests for behavior you change.
3. Run `cargo test --workspace`, `cargo clippy --workspace --all-targets` and
   `cargo fmt --all` before opening a pull request.
4. AI tools and agents are fine for most changes. Changes to
   `crates/harness-core` need human review. See
   [CONTRIBUTING.md](CONTRIBUTING.md#using-ai-tools-and-agents).

By contributing you agree that your contributions are licensed under the
Apache License 2.0.

## Get involved

- **Try it:** `cargo build --release -p orcacode`, then run `target/release/evcore --plan` in any repo.
- **Star the repo** if EvCore is useful to you. It helps other people find it.
- **Read the upstream [field manual](https://orcapods.ai/orcacode/docs/#start)** for the modes, tools and commands inherited from Orcacode.
- **Tell us what broke** or what you want next in [EvCore issues](https://github.com/oigorbrito/EvCore/issues).

## License

EvCore is derived from Orca Harness and Orcacode, which are licensed under the
[Apache License, Version 2.0](LICENSE). The upstream copyright notice
(Copyright 2026 Okik Org) is retained in [`LICENSE`](LICENSE) and
[`NOTICE`](NOTICE). Changes made for EvCore are listed in
[PROVENANCE.md](PROVENANCE.md).

## Security, maturity, and repository harness

- **Security policy:** report vulnerabilities according to [SECURITY.md](SECURITY.md).
- **Maturity & project state:** observable repository state and OSPS target level are tracked in [policy/project-state.json](policy/project-state.json) and [docs/MATURITY.md](docs/MATURITY.md).
- **Harness verification:** run `python scripts/harness.py` and `python -m unittest discover -s tests -v`.
