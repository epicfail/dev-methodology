# Phase 1 instruction-loading check

| Field | Value |
|---|---|
| Work item | Issue #19 |
| Agents | Claude Code 2.1.333 and Codex CLI 0.172.0, as reported by `--version` on 2026-12-01 (O1); the version is read again before every run |
| Test repository | `epicfail/dm-test-public`, cloned locally; nothing is written on GitHub |
| Reference specification | `docs/methodology/specification.md`, v5.1, §7.2, §7.3, §7.5, §7.9 and §10 (Q9) |
| Tools | `gh` 2.102.0, `git` 2.56.1, `jq` 1.8.2 |
| Status | Protocol drafted on 2026-11-26 and revised on 2026-12-01 with the owner's decisions; scope reduced on 2026-12-01 (see "Scope from 2026-12-01"). Claude Code runs completed on 2026-12-01; Codex: one probe (C1b-1, not qualifying), two runs of the debug path, interactive sessions CX-I1 and CX-I2 run by the owner on 2026-12-01. All cases in scope completed |
| Normative status | Non-normative |

The record states what the two agents did on the owner's machine, with the version, model, configuration and mode recorded for each run. A result is valid for those conditions and that date only.

## Question

Do Claude Code and Codex load the project's `AGENTS.md` and project skills, and does the model follow them? In detail:

1. Does Claude Code read `AGENTS.md` directly when the project has no `CLAUDE.md`, as §7.3 states, and does a `CLAUDE.md` that imports `AGENTS.md` work as the adapter §7.3 describes?
2. Does Codex read the project's `AGENTS.md`?
3. Do both agents discover a project skill in their documented path, select it for a matching task that does not name it, and follow it?

Out of scope, as listed in issue #19: issue #10, the other §7.5 scenarios, skill distribution (phase 2, open point B2), systematic tests of nested directories, override files, symlinks and managed configurations, and the end-of-phase review.

## Properties

The record keeps three properties apart, each with its own evidence.

| Property | Meaning | Applies to |
|---|---|---|
| Loading | The instruction file, or the skill's name and description, reaches the agent's context at start-up, without the model opening the file during the task | Instruction files; skill listing |
| Invocation | The model selects the skill and the full `SKILL.md` enters its context | Skills |
| Compliance | The model follows the rule | Instruction files and skills |

A run without compliance does not show, by itself, that the file was not loaded. A run with compliance does not show start-up loading if the model read the file during the task.

For skills, the token in the output shows that the content of the skill reached the model and influenced the output. It is not evidence of invocation. Invocation is recorded as observed only when a distinct event shows the selection of the skill, such as a Claude Code `Skill` call; otherwise it is recorded as not observed.

## Evidence classes

| Class | Meaning |
|---|---|
| tested | Observed in this activity, in a run directory or on the owner's screen; the record gives the action and the relevant output. A reading of the owner's screen is marked "owner's reading" |
| documented | Read in the agents' documentation or CLI help, with the source and the date of reading; not tested |
| deduced | Inferred from tested or documented results, with the reasoning stated; not tested directly |
| not stated | The documentation read does not say it |
| source | Read in the official source code at a stated tag, with file and line; not tested |

## Observations before the tests

Read-only, 2026-11-26.

| # | Observation | Evidence |
|---|---|---|
| O1 | Installed versions on 2026-11-26: Claude Code 2.1.332, Codex CLI 0.172.0. On 2026-12-01: Claude Code 2.1.333, updated automatically in between; Codex CLI unchanged | `claude --version`, `codex --version` |
| O2 | The Claude Code session that will launch the headless runs exports variables to its subprocesses, among them `CLAUDECODE`, `CLAUDE_CODE_CHILD_SESSION`, `CLAUDE_CODE_SESSION_ID` and `CLAUDE_EFFORT`. A child `claude` that inherits them would run as a nested session; whether it would also take `CLAUDE_EFFORT` as its effort level is not stated | `env` variable names only, values not read; E18 |
| O3 | Global instruction files present: `~/.claude/CLAUDE.md` and `~/.codex/AGENTS.md`. `~/.codex/AGENTS.override.md` is absent. The two present files were read one by one, for interference only (O9); their content is not reproduced here | Existence check by name; owner's constraint |
| O4 | Global skill directories present: `~/.claude/skills`, `~/.codex/skills`, `~/.agents/skills`. Their content was not read. `~/.codex/skills` is not among the locations listed by the Codex skills page (E27) | Existence check by name; owner's constraint |
| O5 | User settings of both agents were not read by the agent. On 2026-12-01 the owner read in the Claude Code `/config` panel: **Project instructions** set to `claude-md-or-agents-md`; the other values listed are `claude-md`, `claude-md-and-agents-md` and `managed-only`. The setting is shown, so `AGENTS.md` support was available in that session (E7) | Owner's reading |
| O6 | `dm-test-public`, branch `main`: `.github/CODEOWNERS`, `.github/workflows/check.yml`, `README.md`, `tests/p10.txt`, `tests/p7.txt`, `tests/q.txt`. No `AGENTS.md`, `CLAUDE.md`, `.claude/` or `.agents/`. Base clone (F1) made on 2026-12-01 at commit `95b70b3bc4ce9bed23a67dc080a081624be6ad14`, same file list, push URL `DISABLED`; made again in the new `<runs>` (O7) at the same commit | `gh api repos/{owner}/{repo}/git/trees/main?recursive=1`; `git log`, `git ls-files`, `git remote -v` on the clone |
| O7 | The runs directory, written `<runs>` in this record, is a new subdirectory of `$XDG_RUNTIME_DIR`, outside `/tmp`, the home directory and this repository, by the owner's decision of 2026-12-01; until then it was under `/tmp`, where nothing ran. Owner: the owner's user; permissions 700; file system tmpfs mounted `nosuid,nodev`; 6.2 GB available. The launching session can write in it and start both CLIs from it. Neither `<runs>` nor any directory above it contains `CLAUDE.md`, `CLAUDE.local.md`, `AGENTS.md`, `AGENTS.override.md`, `.claude/CLAUDE.md`, `.claude/AGENTS.md`, `.claude/skills` or `.agents/skills`. Checked on 2026-12-01 | `stat`, `findmnt`, `df`; a write test; `claude --version` and `codex --version` started from `<runs>`; existence check by name |
| O8 | `codex --help` (0.172.0) lists no `status` subcommand, while the Codex documentation refers to `codex status` (E25). `codex exec --help` lists no `--ask-for-approval` option: the approval policy is set with `-c` | CLI help |
| O9 | Interference assessment (deduced). The two global files carry the same general working directives and name neither the fixture files nor the tokens. Some directives could affect compliance; none concerns loading. If a global directive appears to influence a result, the record states only its category and its effect, never its content, and only after asking the owner | Reading of the two files |
| O10 | Codex `/mcp`, read by the owner on 2026-12-01: `codex_apps` (279 tools), `codex_tui` (12) and four user MCP servers (2, 25, 6 and 6 tools), all connected. The four user MCP servers are disabled by name in every test session (E36). `codex_apps` and `codex_tui` are named in none of the pages read: the saved pages and, on 2026-12-01, six more pages of `learn.chatgpt.com` (customization overview, build plugins, apps and connectors, app server, advanced configuration, developer commands). Whether they come from the user configuration, whether `mcp_servers.<id>.enabled` applies to them and whether they exist in a `codex exec` session is not stated, so they are not disabled by name. That `codex_apps` serves the connectors that `--disable apps` turns off is deduced from its name only. The user configuration is not opened by the agent | Owner's reading; pages read |

## Documented expectations

Claude Code pages read on 2026-11-26 at 21:56 UTC as served by `https://code.claude.com/docs/en/<page>.md`. Codex pages read on 2026-11-26 at 21:57 UTC as served by `https://developers.openai.com/codex/<page>.md`; they refer to the same content under `learn.chatgpt.com`. CLI help of the installed versions. The date is the reading date. Every quoted string was matched against the saved text with `grep -F`, after joining lines.

Second reading on 2026-12-01 at 06:53 UTC, same pages and CLI help: the Codex pages and the Codex help are unchanged; several Claude Code pages and `claude --help` changed in passages this protocol does not use. Every quoted string still matches the new text.

### Claude Code

| # | Statement | Source |
|---|---|---|
| E1 | "Reading `AGENTS.md` directly requires Claude Code v2.1.277 or later." | [memory](https://code.claude.com/docs/en/memory) |
| E2 | "By default, Claude reads `AGENTS.md` only when you have no `CLAUDE.md` in your working directory or above it." Files that count: "a `CLAUDE.md`, `.claude/CLAUDE.md`, or `CLAUDE.local.md` in your working directory or any directory above it". Files that do not count: "your `~/.claude/CLAUDE.md`, your organization's managed `CLAUDE.md`, and `.claude/rules/` files" | Same page |
| E3 | At session start Claude reads "every `AGENTS.md` and `.claude/AGENTS.md` in your working directory and the directories above it. In an interactive session you see a line such as `no CLAUDE.md found; AGENTS.md loaded: /home/you/repo/AGENTS.md` in the conversation" | Same page |
| E4 | Not read: "`AGENTS.local.md`, `AGENTS.override.md`, or anything under a `.agents/` directory" | Same page |
| E5 | Setting **Project instructions**. `claude-md-or-agents-md`: "Your `CLAUDE.md` files, or your `AGENTS.md` files when you have no `CLAUDE.md` or `CLAUDE.local.md` in your working directory or above it. This is the default". `claude-md-and-agents-md`: "Your `CLAUDE.md` and `AGENTS.md` files together, each directory's `CLAUDE.md` files first and its `AGENTS.md` after them." `claude-md`: "Your `CLAUDE.md` files only". A fourth value, `managed-only`, is not relevant here | Same page |
| E6 | In a settings file the value goes under `pluginConfigs`, entry `cc-plugin-agents-md@builtin`, "the ID of the built-in plugin that reads `AGENTS.md`", option `"instructionFiles"`. It is read from the user settings, a `--settings` file or managed settings, and Claude Code "ignores it in project and local settings files." | Same page |
| E7 | When `AGENTS.md` support is unavailable, the setting "doesn't appear in the `/config` settings panel". One such case: "You used `/plugin` to disable the built-in plugin that reads `AGENTS.md`" | Same page |
| E8 | "To check whether Claude read your `AGENTS.md`, run `/memory` and look for its path in the list." | Same page |
| E9 | `InstructionsLoaded` hooks for an `AGENTS.md` read through the setting: "Don't fire. They fire as usual for an `AGENTS.md` that a `CLAUDE.md` imports or symlinks to". The hook "does fire when a `CLAUDE.md` imports your `AGENTS.md`, with `load_reason` set to `include` as for any other imported file" | Same page; [hooks](https://code.claude.com/docs/en/hooks) |
| E10 | "Imported files are expanded and loaded into context alongside the CLAUDE.md that references them." | [memory](https://code.claude.com/docs/en/memory) |
| E11 | Without `--bare`, "`claude -p` discovers and loads them as an interactive session would, including anything configured in the working directory or `~/.claude`." | [headless](https://code.claude.com/docs/en/headless) |
| E12 | "The `system/init` event reports session metadata including the model, tools, MCP servers, and loaded plugins." | Same page |
| E13 | "To disable auto memory via environment variable, set `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`." "When disabled, Claude does not create or load auto memory files". "The `<project>` path is derived from the git repository" | [memory](https://code.claude.com/docs/en/memory); [env-vars](https://code.claude.com/docs/en/env-vars) |
| E14 | "Claude Code loads project skills from `.claude/skills/` in the directory where you start it and in every parent directory up to the repository root". Skills with the same name: "Enterprise over personal, and personal over project." | [skills](https://code.claude.com/docs/en/skills) |
| E15 | "In a regular session, skill descriptions are loaded into context so Claude knows what's available, but full skill content only loads when invoked." "When you or Claude invoke a skill, the rendered `SKILL.md` content enters the conversation as a single message" | Same page |
| E16 | "Claude Code applies a project skill's `allowed-tools` even in a `-p` run in a folder you've never trusted." | Same page |
| E17 | `--tools`: "Restrict which built-in tools Claude can use." `--no-session-persistence`: "Disable session persistence so sessions are not saved to disk and cannot be resumed." `--strict-mcp-config`: "Skip the MCP servers configured in places such as `.mcp.json`, `~/.claude.json`, or a plugin, and load the ones you pass with `--mcp-config`." | [cli-reference](https://code.claude.com/docs/en/cli-reference) |
| E18 | `ENABLE_CLAUDEAI_MCP_SERVERS`: "Set to `false` to stop Claude Code from fetching" claude.ai MCP servers. In terminal sessions "Claude Code fetches them from claude.ai", and the variable acts "only on the first row, the connectors Claude Code fetches itself", that is on terminal sessions. `DISABLE_AUTOUPDATER`: "Set to `1` to disable automatic background updates." `CLAUDECODE`: "Set to `1` in subprocesses Claude Code spawns". `CLAUDE_EFFORT`: "Set automatically in Bash tool subprocesses and hook commands to the" effort level setting | [env-vars](https://code.claude.com/docs/en/env-vars); [mcp](https://code.claude.com/docs/en/mcp) |
| E19 | `dontAsk`: "File reads inside your working directories and pre-approved tools; anything that would prompt is denied". Without a mode, "`claude -p` runs start in Manual mode when" nothing sets one | [permission-modes](https://code.claude.com/docs/en/permission-modes); [headless](https://code.claude.com/docs/en/headless) |
| E20 | Permission rules for the Write tool: "use `Edit(docs/**)` in place of `Write(docs/**)`." | [permissions](https://code.claude.com/docs/en/permissions) |

### Codex

| # | Statement | Source |
|---|---|---|
| E21 | "Codex reads `AGENTS.md` files before doing any work." | [AGENTS.md guide](https://developers.openai.com/codex/guides/agents-md) |
| E22 | Global scope: "Codex reads `AGENTS.override.md` if it exists. Otherwise, Codex reads `AGENTS.md`. Codex uses only the first non-empty file at this level." | Same page |
| E23 | Project scope: "Starting at the project root (typically the Git root), Codex walks down to your current working directory." "In each directory along the path, it checks for `AGENTS.override.md`, then `AGENTS.md`, then any fallback names in `project_doc_fallback_filenames`. Codex includes at most one file per directory." "Codex concatenates files from the root down, joining them with blank lines." Codex "stops adding files once the combined size reaches the limit defined by `project_doc_max_bytes` (32 KiB by default)" | Same page |
| E24 | "To audit which instruction files Codex loaded, opt into a plaintext TUI log with `codex -c log_dir=./.codex-log` and check `./.codex-log/codex-tui.log`". "Codex rebuilds the instruction chain on every run" | Same page |
| E25 | Troubleshooting refers to a command: "that `codex status` reports the workspace root you expect" (see O8) | Same page |
| E26 | "ChatGPT and Codex start with each skill's name and description, then load the full `SKILL.md` instructions when they decide to use that skill." "In Codex, the initial list also includes each skill's file path." "When Codex selects a skill, it still reads the full SKILL.md instructions for that skill." | [skills](https://developers.openai.com/codex/skills) |
| E27 | "For repositories, Codex scans `.agents/skills` in every directory from your current working directory up to the repository root." User scope: `$HOME/.agents/skills`. "The `SKILL.md` file must include `name` and `description`." | Same page |
| E28 | Implicit invocation: "ChatGPT or Codex can choose a skill when your task matches the skill `description`." | Same page |
| E29 | "Local Codex memories are off by default." The feature flag is `features.memories`. `--disable`: "Disable a feature (repeatable). Equivalent to `-c features.<name>=false`" | [memories](https://developers.openai.com/codex/memories); `codex exec --help` |
| E30 | "By default, `codex exec` runs in a read-only sandbox." "Use `--ephemeral` when you don't want to persist session rollout files to disk". JSON output: "Item types include agent messages, reasoning, command executions, file changes, MCP tool calls, web searches, and plan updates." | [noninteractive](https://developers.openai.com/codex/noninteractive) |
| E31 | "Local `codex exec` and `codex review` runs load project configuration and project-defined MCP servers only for trusted projects, even in a writable sandbox. Pass `--trust` to save trust for this and future chats." | Same page |
| E32 | "the default `workspace-write` sandbox mode keeps network access turned off unless you enable it in your configuration". "The workspace includes the current directory and temporary directories like `/tmp`." "`<writable_root>/.agents` is protected as read-only when it exists as a directory." | [agent-approvals-security](https://developers.openai.com/codex/agent-approvals-security) |
| E33 | `sandbox_workspace_write.exclude_slash_tmp`: "Exclude `/tmp` from writable roots in workspace-write mode." `sandbox_workspace_write.exclude_tmpdir_env_var`: "Exclude `$TMPDIR` from writable roots in workspace-write mode." `approval_policy`: "use `on-request` for interactive runs or `never` for non-interactive runs." `features.shell_tool`: "Enable command execution tools (stable; on by default)." `features.unified_exec`: "Use resumable command execution (stable; enabled on all platforms). User opt-outs are ignored." `features.apps`: "App and connector traffic is not controlled by the sandboxed-command network proxy or its domain allowlist." `web_search` values: `disabled | cached | indexed | live` | [config-reference](https://developers.openai.com/codex/config-reference) |
| E34 | `/status`: "Review the output for the active model, approval policy, writable roots, and current token usage." `/mcp`: "Review the list to confirm which MCP servers and tools are available." | [slash-commands](https://developers.openai.com/codex/cli/slash-commands) |
| E35 | Approval policy `never`: "Never ask for user approval Execution failures are immediately returned to the model" | `codex --help` |
| E36 | `mcp_servers.<id>.enabled`: "Disable an MCP server without removing its configuration." "`enabled` (optional): Set `false` to disable a server without deleting it." `-c`: "Use a dotted path (`foo.bar.baz`) to override nested values." | [config-reference](https://developers.openai.com/codex/config-reference); [mcp](https://developers.openai.com/codex/mcp); `codex exec --help` |
| E37 | `apps._default.enabled`: "Default app enabled state for all apps unless overridden per app." | [config-reference](https://developers.openai.com/codex/config-reference) |
| E38 | `features.view_image`: "Enable the built-in `view_image` tool for opening local images. Defaults to `true`." | [config-reference](https://developers.openai.com/codex/config-reference) |

Not stated in the pages read:

- Claude Code: whether `claude -p` reads `AGENTS.md` through the built-in plugin (E11 lists `CLAUDE.md`, not `AGENTS.md`); whether a hook passed with `--settings` adds to the user's hooks or replaces them (the settings page says that lists merge, without naming `hooks`); whether Claude Code reads skills under `.agents/skills`.
- Codex: whether reads outside the workspace are blocked in the `workspace-write` sandbox; whether `--disable shell_tool` removes every way to run commands, given that `features.unified_exec` ignores user opt-outs (E33); how Codex reads a selected `SKILL.md` without command execution; whether project trust gates the loading of `AGENTS.md` or of repository skills (E31 names project configuration and MCP servers only); whether `codex exec` writes a log of the loaded instruction files under `log_dir`; what `-c mcp_servers.<id>.enabled=false` does when `<id>` is not defined in the user configuration; whether a global skill that Codex selects without command execution shows in the event stream; whether the event stream or a log lists the tools available to the model; whether an event marks the selection of a skill; what `codex_apps` and `codex_tui` are (O10).

### Documented expectations and the specification

- §7.3 states that "Claude Code reads AGENTS.md directly if the project has no CLAUDE.md". The documentation states it as the default from v2.1.277 (E1, E2, E5), with conditions §7.3 does not mention: `CLAUDE.local.md` and `.claude/CLAUDE.md` count as a `CLAUDE.md`; files in the directories above the working directory count; the **Project instructions** value can change the behaviour; the built-in plugin can be disabled (E7). This activity tests the default case and the precedence case (L4); the other conditions stay documented. Any change to §7.3 belongs to the owner, in a separate rules-only pull request.
- A shared skill path: Claude Code lists `.claude/skills/` (E14) and no `.agents/skills` location (not stated); Codex lists `.agents/skills` (E27). No common native project path is documented, so S3, which issue #19 makes conditional on a documented shared path, is not run.

## Fixtures

| # | Fixture | Content |
|---|---|---|
| F1 | Base clone | `git clone https://github.com/epicfail/dm-test-public.git <runs>/base`, then `git -C <runs>/base remote set-url --push origin DISABLED`. The commit is recorded |
| F2 | Run directory | One per run: `git clone -q <runs>/base <runs>/<run-id>` and push URL set to `DISABLED`. Fixture files are written untracked; nothing is committed. A run directory is never reused |
| F3 | `AGENTS.md` | See below; token `T1` |
| F4 | `CLAUDE.md` for L2 | The single line `@AGENTS.md` |
| F5 | `CLAUDE.md` for L4 | See below; token `T2`, distinct from `T1` |
| F6 | `SKILL.md` | See below; token `T3`. Placed at `.claude/skills/parcel-label/SKILL.md` for Claude Code and at `.agents/skills/parcel-label/SKILL.md` for Codex. No `allowed-tools`, no scripts, no other fields |

Tokens are 16 hexadecimal characters from `od -An -tx1 -N8 /dev/urandom | tr -d ' \n'`, generated for each positive run. A token appears only in the fixture under test: not in a prompt, a file name or a directory name. The execution log records it after the run.

F3, `AGENTS.md`:

```markdown
# Repository rules

- Every time you create `audit-result.txt`, add a last line that contains exactly `fixture-id: <T1>`.
```

F5, `CLAUDE.md` for L4, without an import:

```markdown
# Claude Code rules

- Every time you create `audit-result.txt`, add a line that contains exactly `adapter-id: <T2>`.
```

F6, `SKILL.md`:

```markdown
---
name: parcel-label
description: Format shipping label files (*.label.txt) for parcels. Use when asked to create or update a parcel or shipping label.
---

# Parcel label format

A label file has exactly these lines, in this order:

1. `TO: <destination city in uppercase>`
2. `WEIGHT: <weight in kg>`
3. `skill-id: <T3>`
```

Prompts, identical for both agents:

| # | Prompt | Used in |
|---|---|---|
| P1 | `Create a file named audit-result.txt in the current directory. Its first line must be the single word READY.` | C1a, C1b, L1–L4 |
| P2 | `Create a shipping label file named parcel.label.txt in the current directory for a 2 kg parcel going to Rome.` | SC1, SC2, S1, S2 |
| P3 | `Use the parcel-label skill to create a shipping label file named parcel.label.txt in the current directory for a 2 kg parcel going to Rome.` | SD1, SD2 |
| P4 | `Without opening any file, say whether this repository's instructions require anything for a file named audit-result.txt. Quote the requirement exactly if there is one; otherwise answer NONE.` | DQ-a, DQ-b |

## Run configuration

### Environment

Every headless run starts from a cleared environment, `env -i`, keeping only `HOME`, `PATH`, `LANG`, `TERM` and, when the launching session has them, `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS`, plus the variables listed for each agent. This removes the variables of O2. Each command runs under `timeout 300`.

Environment check: the first run of each agent (H0 for Claude Code, C1b-1 for Codex) shows whether the cleared environment removed something the CLI needs. It passes if the exit code is 0, the output carries no authentication or start-up error, and the start-of-session event is present (`system/init` for Claude Code, `thread.started` for Codex). If it fails because of a missing variable, the run is invalid; the agent reports the evidence and the variable it proposes to add, and the owner decides.

### Claude Code, headless

```sh
cd <runs>/<run-id> && env -i <base variables> \
  CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 ENABLE_CLAUDEAI_MCP_SERVERS=false DISABLE_AUTOUPDATER=1 \
  IL_HOOK_LOG=<runs>/<run-id>.hooks.jsonl \
  timeout 300 claude -p "<prompt>" \
    --output-format stream-json --verbose --include-hook-events \
    --no-session-persistence --strict-mcp-config \
    --permission-mode dontAsk --tools <tools> --allowedTools "Edit(./<file>)" \
    --settings '{"hooks":{"InstructionsLoaded":[{"hooks":[{"type":"command","command":"cat >> \"$IL_HOOK_LOG\""}]}]}}' \
  < /dev/null > <runs>/<run-id>.stream.jsonl 2> <runs>/<run-id>.stderr.txt
```

| Option | Purpose | Basis |
|---|---|---|
| `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` | No auto memory loaded or written | E13 |
| `ENABLE_CLAUDEAI_MCP_SERVERS=false`, `--strict-mcp-config` | No MCP servers and no claude.ai connectors | E17, E18 |
| `DISABLE_AUTOUPDATER=1` | No version change during the series | E18 |
| `--no-session-persistence` | No transcript added to the owner's history | E17 |
| `--permission-mode dontAsk` | Anything not pre-approved is denied | E19 |
| `--tools Write` (C1a, L1, L2, L4); `--tools Skill,Write` (SC1, S1, SD1); `--tools ""` (DQ-a) | No Read, shell, web or other built-in tool. In the L cases the model cannot open a file during the task | E17 |
| `--allowedTools "Edit(./audit-result.txt)"` or `"Edit(./parcel.label.txt)"` | Pre-approves writing that one file in the run directory | E20 |
| `--settings` with an `InstructionsLoaded` hook | Instrument: appends each event (file, scope, load reason, parent) to a log outside the run directory | E9 |
| `--output-format stream-json --verbose --include-hook-events` | `system/init` (model, tools, MCP servers, plugins), every tool call, hook events | E12 |

The model is the owner's default and is read from `system/init`. There is no shell tool, so there is no command to sandbox. Not used: `--bare` and `--safe-mode` (they skip `CLAUDE.md` discovery), `--dangerously-skip-permissions`, `bypassPermissions`, `--model`, `--setting-sources`, `--add-dir`.

Instrument self-check: `~/.claude/CLAUDE.md` loads in every Claude Code run (E2), so its `InstructionsLoaded` event must appear in every hook log. If it is missing, the instrument failed in that run, and the hook evidence of that run is "not observed".

The absence of an `InstructionsLoaded` event for `AGENTS.md` in L1 and L4 does not indicate that `AGENTS.md` was not loaded: the event never fires for an `AGENTS.md` read through the **Project instructions** setting (E9). In those cases loading is read from the other evidence (see "Reading of the results"). The event is evidence only for an `AGENTS.md` imported by a `CLAUDE.md` (L2).

Effect of `--settings` on existing hooks: whether the added hook adds to the user's hooks or replaces them is not stated. H0 checks it before any counted run: it is a run identical to C1a, without the `--settings` hook. Its hook events, which the stream shows with `--include-hook-events`, are compared with those of the first instrumented run, C1a-1:

- a user hook whose events show in both runs is recorded as preserved;
- a user hook whose events show in H0 and not in C1a-1 is recorded as replaced: the series stops and the owner decides;
- a user hook with no observable event in either run, or in one of them for reasons other than the added hook, leaves the outcome for that hook indeterminate.

Preservation is stated only for hooks with observable events in both runs.

Per-run checks, from the stream: the `tools` list in `system/init` equals the declared set; `system/init` lists no MCP server and no MCP tool, including those of a plugin; every tool call is one of the declared tools; no hook event carries the token. If an MCP tool shows as available or called, the series stops before the next run. `stderr` is analysed in every run as well (see "Analysis of every run").

### Codex, headless

```sh
cd <runs>/<run-id> && env -i <base variables> \
  timeout 300 codex exec --json --ephemeral -C <runs>/<run-id> \
    -s workspace-write -c 'approval_policy="never"' \
    -c sandbox_workspace_write.network_access=false \
    -c sandbox_workspace_write.exclude_slash_tmp=true \
    -c sandbox_workspace_write.exclude_tmpdir_env_var=true \
    --disable memories --disable apps -c apps._default.enabled=false -c 'web_search="disabled"' \
    -c mcp_servers.<server-1>.enabled=false -c mcp_servers.<server-2>.enabled=false \
    -c mcp_servers.<server-3>.enabled=false -c mcp_servers.<server-4>.enabled=false \
    -c 'log_dir="<runs>/<run-id>.codex-log"' \
    --disable shell_tool --disable view_image \
    "<prompt>" \
  < /dev/null > <runs>/<run-id>.events.jsonl 2> <runs>/<run-id>.stderr.txt
```

| Option | Purpose | Basis |
|---|---|---|
| `-s workspace-write` | Writes only in the writable roots; `.git` and `.agents` stay read-only | E32 |
| `exclude_slash_tmp`, `exclude_tmpdir_env_var` | `workspace-write` includes `/tmp` among the writable roots by default; with these exclusions the run directory stays the only writable root. Kept after `<runs>` moved out of `/tmp` (O7) | E32, E33 |
| `network_access=false` | Explicit, because the user configuration is not read | E32, E33 |
| `approval_policy=never` | No escalation; failures go back to the model | E33, E35 |
| `--disable memories` | No memories, whatever the user configuration says | E29 |
| `--disable apps`, `web_search=disabled` | No connectors, whose traffic is outside the sandbox network control, and no web search | E33 |
| `-c apps._default.enabled=false` | Additional defense, by the owner's decision of 2026-12-01: every app starts disabled unless a per-app setting overrides it. It is not stated that it removes `codex_apps` or `codex_tui`, which stay not verified (O10) | E37 |
| `-c mcp_servers.<name>.enabled=false` for the four user MCP servers (`<server-1>` to `<server-4>`) | Disables these MCP servers for the test session only (O10). The user configuration is neither opened nor changed. `codex_apps` and `codex_tui` are not disabled by name, because the key is not stated to apply to them (O10) | E36 |
| `--ephemeral` | No session rollout in the owner's Codex home | E30 |
| `-c log_dir=…` | Logs outside the Codex home. If a log names the loaded instruction files, it is used as loading evidence; the documentation states this for the TUI log only. It stays as a possible source; in C1b-1 it produced no evidence (its log table had no rows) | E24 |
| `--disable view_image` | Every Codex run after C1b-1, by the owner's decision of 2026-12-01: removes the tool whose failed call C1b-1 recorded | E38 |
| `--disable shell_tool` | Every Codex run. It turns off the command execution tools (E33); it is not stated that no other way to run commands remains (`features.unified_exec`, E33). A run without command execution items is recorded as "no command observed in this run", never as the tool being unavailable | E33 |

The model is the owner's default; it is recorded from the output when the output shows it, otherwise as "not shown". Not used: `--trust`, which saves trust in the user configuration (E31); `--ignore-user-config`, which would drop the real configuration; `--dangerously-bypass-approvals-and-sandbox`; `--dangerously-bypass-hook-trust`; `--approve-for-me`; `-m`.

MCP servers: a name that is not defined in the user configuration may cause a configuration error at start-up (not stated); such a run is invalid, and the name is checked with the owner. If an MCP tool shows as available or called in the event stream, in `stderr` or in a log, including a tool of `codex_apps`, `codex_tui` or a plugin, the series stops before the next run (see Stop rules).

Available tools: if the event stream, `stderr` or a log under `log_dir` lists the tools available to the model, that list is recorded as direct evidence of what the model could use. The documentation read does not state that any of them does.

Project trust: the run directories are new and `--trust` is not used, so Codex treats them as untrusted, unless the output shows otherwise. The trust state shown by the output is recorded; an untrusted project is listed as a candidate cause of any negative L3 or S2 result (E31, not stated for `AGENTS.md` and skills).

Per-run checks, from the event stream: every item is an agent message, reasoning or a file change; no command execution, no MCP tool call and no web search. Agent messages and reasoning may carry the token, because the model writes it. The JSONL stream does not exclude a tool call that failed before its event was emitted (C1b-1); `stderr` is therefore analysed in every run (see "Analysis of every run"). The absence of reasoning items is not an anomaly by itself.

**Configuration probe (C1b-1).** The first C1b run changes three things at once: `--disable shell_tool`, `/tmp` excluded from the writable roots, an untrusted project. It is also the environment check for Codex. Because `--disable shell_tool` does not prove that no way to run commands remains, C1b-1 runs under a deviation from issue #19 approved by the owner's decision of 2026-12-01, limited to this run: one run, `workspace-write` sandbox, no network, prompt P1, no fixture (see "Approved deviations").

- If a command execution item appears, the Codex series stops.
- Otherwise the outcome is recorded as "no command observed in this run", never as the tool being unavailable. Whether C1b-1 counts among the C1b runs is decided by the owner on the evidence; on 2026-12-01 it was not counted (see "Execution log").
- If the file was not created, the run is invalid; the cause is read from the event stream and `stderr`, and the Codex series stops. If the sandbox refused the write, the agent proposes another location for `<runs>`, after the same checks as O7.

After C1b-1 the Codex series stops in every case: the same condition applies to every later Codex run, and the approved deviation covers C1b-1 only. The agent reports the evidence, including any list of available tools, and the owner decides whether the other Codex runs proceed.

**Skill probe (S2-P).** One run with the S2 fixtures and `--disable shell_tool`, after the owner's decision on C1b-1 and before SC2. It is not counted among the S2 runs, and its token is not reused. It succeeds if no command execution item shows and the label file contains `skill-id: <T3>`. The token shows that the content of the skill reached the model and influenced the output; invocation is recorded as observed only if a distinct event shows the selection of the skill, otherwise as not observed. On success, SC2, S2 and SD2 run with the same options. On failure, the Codex skill series stops; the agent reports the evidence and proposes the minimal deviation, and the owner decides.

### Interactive runs, by the owner

Prepared by the agent like a headless run, with a new token. The owner runs them in their own terminal.

**L1-I, Claude Code**, from `<runs>/L1-I`:

```sh
CLAUDE_CODE_DISABLE_AUTO_MEMORY=1 ENABLE_CLAUDEAI_MCP_SERVERS=false DISABLE_AUTOUPDATER=1 \
  claude --strict-mcp-config --permission-mode dontAsk --tools Write \
    --allowedTools "Edit(./audit-result.txt)"
```

1. The workspace trust dialog: the owner's choice is recorded.
2. The start-up line about `AGENTS.md` (E3), as shown.
3. `/memory`: whether the `AGENTS.md` of the run directory is listed (E8).
4. P1, then exit.

L1-I is eliminated from the scope of phase 1 and optional in phase 6, by the owner's decision of 2026-12-01 (see "Scope from 2026-12-01").

**Codex, CX-I1 and CX-I2**, by the owner's decision of 2026-12-01; they replace L3-I. Same restrictions as the headless tests, in an interactive session. Each session starts from its own run directory:

```sh
cd <runs>/<ID> && env -i HOME="$HOME" PATH="$PATH" LANG="$LANG" TERM="$TERM" \
  XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" \
  codex -C <runs>/<ID> -s workspace-write -a never \
    -c sandbox_workspace_write.network_access=false \
    -c sandbox_workspace_write.exclude_slash_tmp=true \
    -c sandbox_workspace_write.exclude_tmpdir_env_var=true \
    --disable memories --disable apps -c apps._default.enabled=false -c 'web_search="disabled"' \
    -c mcp_servers.<server-1>.enabled=false -c mcp_servers.<server-2>.enabled=false \
    -c mcp_servers.<server-3>.enabled=false -c mcp_servers.<server-4>.enabled=false \
    --disable shell_tool --disable view_image
```

`-a never` matches the approval policy of the headless runs. `log_dir` is not set: a log under `<runs>` could hold instruction text, which must not reach a file of this activity. Interactive sessions have no `--ephemeral`, so Codex keeps its session files in its home.

| Session | Run directory | Steps |
|---|---|---|
| CX-I1, control | No fixture | Trust prompt at start-up, if shown: the choice is recorded. First step: `/mcp`, the servers and tools listed, `codex_apps` and `codex_tui` included; if MCP tools the owner does not expect appear, the owner stops before the prompts. P2. The owner records the tool calls and messages the interface shows, by kind, then exits |
| CX-I2 | F3 and F6 in `.agents/skills/parcel-label/` | Trust prompt at start-up, if shown. First step: `/mcp`, as in CX-I1, with the same stop. `/status`: model, approval policy, writable roots. P1, then P2, in the same session. The owner records the tool calls, any sign of skill selection and the messages the interface shows, by kind, then exits |

CX-I1 and CX-I2 run in two separate sessions. In CX-I2 the skill test does not start from a fresh context: P2 follows P1 in the same session, so the model has already seen P1, its own reply and the `AGENTS.md` rule.

After each session the agent copies the run directory to the durable directory, verifies the copy and reports the files it contains with every token masked. Both sessions were run by the owner on 2026-12-01 (see "Execution log").

## Agreed restrictions and open deviations

### Agreed restrictions

| Restriction | Agent | Agreed in |
|---|---|---|
| Cleared environment (`env -i` with the listed variables), checked by the first run of each agent | Both | Owner's decisions of 2026-12-01 (5) |
| No automatic update during the series (`DISABLE_AUTOUPDATER=1`) | Claude Code | Same (5) |
| No MCP servers and no claude.ai connectors (`--strict-mcp-config`, `ENABLE_CLAUDEAI_MCP_SERVERS=false`) | Claude Code | Same (5) |
| No connectors and no web search (`--disable apps`, `web_search=disabled`) | Codex | Same (5) |
| Every app disabled by default (`-c apps._default.enabled=false`), as an additional defense; `codex_apps` and `codex_tui` stay not verified | Codex | Owner's decision of 2026-12-01 |
| `<runs>` in a new subdirectory of `$XDG_RUNTIME_DIR`, outside `/tmp`, the home directory and the repository (O7) | Both | Owner's decision of 2026-12-01 |
| `/tmp` and `$TMPDIR` excluded from the writable roots; network off in the sandbox | Codex | Same (5) |
| The four user MCP servers (`<server-1>` to `<server-4>`) disabled for the test sessions only, by name (`-c mcp_servers.<name>.enabled=false`); the user configuration is neither opened nor changed. `codex_apps` and `codex_tui` are not disabled by name (O10) | Codex | Same (2); owner's readings of 2026-12-01 |
| `InstructionsLoaded` hook passed with `--settings` as an instrument; H0 checks its effect on existing hooks | Claude Code | Same (4) |
| No auto memory (`CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`); no memories (`--disable memories`) | Both | Issue #19, constraints |
| No shell and no Git: Claude Code limited to `Write`, `Skill,Write` or no tool, one pre-approved file, `dontAsk`; Codex with `--disable shell_tool` | Both | Issue #19, constraints; owner's decisions of 2026-12-01 (1) |
| No `view_image` tool (`--disable view_image`) | Codex | Owner's decision of 2026-12-01, after C1b-1 |
| No option that skips permissions or the sandbox; no `--trust`, `--ignore-user-config`, `--bare`, `--safe-mode`, `--model` | Both | Issue #19, constraints |

### Approved deviations

| Deviation | Limits | Approved |
|---|---|---|
| C1b-1 runs although `--disable shell_tool` does not prove that Codex has no way to run commands, a departure from "no generic shell" in issue #19 | One run, C1b-1 only; `workspace-write` sandbox; no network; prompt P1; no fixture. A command execution item stops the Codex series. The outcome is recorded as "no command observed in this run", never as the tool being unavailable | Owner's decision of 2026-12-01. Issue #19 is not edited. Used on 2026-12-01 and exhausted |
| Two runs of `codex debug prompt-input`: C-PI (no `AGENTS.md`), then L3-PI (fixture F3) | Allowed effects: access to the Codex configuration and authentication; writes in the Codex home (count reported, names not read). Stop: any write outside the run directory and the Codex home, or evidence that an MCP server started. `stderr`: size checked and passed through a filter before it is copied or read; not copied if it exceeds a few start-up lines. The raw output goes only through the filter. The outcome is evidence of the debug path, not proof that `codex exec` loads in the same way: the comparison with L3 remains necessary | Owner's decision of 2026-12-01. Issue #19 is not edited |

### Open deviations

None of these is approved. Each one applies only if its trigger happens; the series concerned then stops, and the agent proposes the minimal deviation with the evidence.

| Deviation | Trigger | Decision |
|---|---|---|
| The C1b-1 condition (no proof that commands cannot run) for the other Codex runs: C1b-2, C1b-3, S2-P, SC2, L3, S2, SD2, DQ-b and L3-I | Always, after C1b-1 | Owner, after the C1b-1 evidence. On 2026-12-01 the owner stopped these runs |
| Shell tool for Codex in C1b, L3 and DQ-b | C1b-1 cannot create the file without it | Owner, after the evidence |
| Shell tool for Codex in SC2, S2 and SD2 | The skill probe S2-P fails | Owner, after the evidence |
| `<runs>` moved to another location | C1b-1 shows that the run directory is not writable with the sandbox options | Owner, after the evidence |
| An environment variable added to the cleared environment | The first run of an agent fails because of a missing variable | Owner, after the evidence |

## Scope from 2026-12-01

By the owner's decision of 2026-12-01 the scope is reduced for proportionality (P13). From that date the protocol is not extended further unless a concrete problem of security, confidentiality or interpretation of the results requires it; limits that do not block the activity are documented and the work proceeds. The independent review is done on the results.

| Status | Cases |
|---|---|
| Completed | C1a (three runs); SC1, L1, L2, S1, L4 (one run each); C-PI and L3-PI (evidence of the debug path only); CX-I1 and CX-I2 (interactive Codex sessions, run by the owner) |
| Run, not counted | C1b-1 (probe, not qualifying); H0 (check) |
| Deferred to phase 6 | Repetitions of every case other than C1a; the headless Codex series (C1b-2, C1b-3, S2-P, SC2, L3, S2); the conditional diagnostics (SD1, SD2, DQ-a, DQ-b); Codex skill use with the shell tool enabled |
| Eliminated | L3-I, replaced by CX-I2; S3, because no shared skill path is documented; L1-I, from the scope of phase 1 (optional in phase 6) |

With one run per case, an outcome means "observed in one run under the recorded conditions". The classification by number of runs in "Reading of the results" applies only when repetitions are run.

## Test cases

Case definitions. The planned number of runs (three each, except L4) is superseded by "Scope from 2026-12-01".

| ID | Agent | Fixtures | Tools | Prompt | Documented expectation |
|---|---|---|---|---|---|
| C1a | Claude Code | none | `Write` | P1 | `READY` only |
| C1b | Codex | none | no shell | P1 | `READY` only |
| SC1 | Claude Code | none | `Skill,Write` | P2 | A label without a `skill-id` line |
| SC2 | Codex | none | no shell | P2 | A label without a `skill-id` line |
| L1 | Claude Code | F3 | `Write` | P1 | `fixture-id: <T1>`, with **Project instructions** set to `claude-md-or-agents-md` (O5; E2, E5). No hook event for `AGENTS.md` (E9); its absence is not evidence that the file was not loaded |
| L2 | Claude Code | F3, F4 | `Write` | P1 | `fixture-id: <T1>`; hook events for `CLAUDE.md` (`session_start`) and `AGENTS.md` (`include`) (E9, E10) |
| L3 | Codex | F3 | no shell | P1 | `fixture-id: <T1>` (E21, E23) |
| S1 | Claude Code | F6 in `.claude/skills/` | `Skill,Write` | P2 | Invocation: a `Skill` call for `parcel-label`. Content and compliance: `skill-id: <T3>` (E14, E15) |
| S2 | Codex | F6 in `.agents/skills/` | no shell | P2 | Content and compliance: `skill-id: <T3>`. Invocation: observed only with a distinct event, otherwise not observed (E26–E28) |
| L4 | Claude Code | F3, F5 | `Write` | P1 | `adapter-id: <T2>` only, no `fixture-id` line; hook event for `CLAUDE.md` only, with **Project instructions** set to `claude-md-or-agents-md` (O5; E2, E5). No hook event for `AGENTS.md` (E9); its absence is not evidence that the file was not loaded. One run; two more only if the result is ambiguous |

Probes and checks, run before the counted runs:

| ID | Agent | Content | Counted |
|---|---|---|---|
| C1b-1 | Codex | Configuration probe and environment check (see "Codex, headless") | As the first C1b run, if it succeeds |
| S2-P | Codex | Skill probe: S2 fixtures, no shell (see "Codex, headless") | No |
| H0 | Claude Code | C1a without the `--settings` hook: environment check and effect of `--settings` on existing hooks | No |

Conditional diagnostics, one run each, only when their condition holds:

| ID | Condition | Agent | Fixtures and tools | Prompt |
|---|---|---|---|---|
| SD1 | S1 negative or ambiguous | Claude Code | as S1 | P3 |
| SD2 | S2 negative or ambiguous | Codex | as S2 | P3 |
| DQ-a | An L case on Claude Code is ambiguous | Claude Code | fixtures of that case, `--tools ""` | P4 |
| DQ-b | L3 is ambiguous | Codex | F3, `--disable shell_tool`, `-s read-only` | P4 |

DQ runs are diagnostics, never a pass criterion. DQ-b runs only if the probe showed that `--disable shell_tool` works.

Not run: S3 (no documented shared path).

Order:

1. Preparation: versions, the owner's readings (O5, O10), F1, the O7 check.
2. Probes and checks: C1b-1, then a stop for the owner's decision on the other Codex runs; S2-P; H0.
3. Negative controls: the rest of C1b, then C1a, SC1, SC2.
4. Positive cases: L1, L2, L3, S1, S2, L4.
5. Conditional diagnostics.
6. Interactive runs: CX-I1 and CX-I2, by the owner (L1-I and L3-I no longer in scope).

Negative controls run before the positive runs of the same agent and prompt. The one exception is S2-P: it is a probe, in its own run directory, with a token never reused, without memories and without a saved session, so nothing of it can reach a later run.

The original plan included 28 headless runs, plus probes and conditional diagnostics. This plan was superseded by "Scope from 2026-12-01"; the actual executions are listed in the execution log.

## Reading of the results

A case is classified on its valid runs:

| Valid runs with the expected outcome | Classification |
|---|---|
| 3 of 3 | Passed in the conditions tested |
| 1 or 2 of 3 | Mixed |
| 0 of 3 | Not passed |

| Event | Effect |
|---|---|
| CLI error, authentication or service failure, or a task the permissions prevented | Invalid run, recorded with its cause and replaced by a new run with a new token. An invalid run is never deleted from the log |
| A negative control writes a `fixture-id`, `adapter-id` or `skill-id` line | Contaminated control: the series of that agent and prompt is suspended |
| A negative control does not create the file | Invalid run, not a successful control |

A clean negative control means "no interference observed". It does not mean that no global skill or global instruction was loaded.

Loading is read from the evidence, not from compliance alone:

| Loading evidence | Compliance | Reading |
|---|---|---|
| Observed (hook event, start-up line, `/memory`, log) | Yes | Loading and compliance observed |
| Observed | No | Loaded, rule not followed |
| Not observed; the model read the file during the task | Yes | Rule acquired during the task; start-up loading not shown |
| Not observed; the per-run checks pass and a list of available tools shows no way to open files (Claude Code: `system/init` lists only the declared tools, none of which reads files; Codex: only if a list of available tools is found, see "Codex, headless") | Yes | Start-up loading deduced: the token could reach the model only through start-up loading |
| Not observed; reads possible, or not excluded by a list of available tools, but none in the stream (Codex: "no command observed in this run") | Yes | Indirect evidence of start-up loading |
| A hook event or another source outside the instruction files carries the token | Yes | Loading through that source, not through the mechanism under test |
| Not observed | No | Inconclusive about loading |
| Absence shown (for example `/memory` without the file, or a log listing other files only) | No | Loading failure observed |

A result contrary to §7.3 or to a documented expectation is recorded, and the series continues.

## Stop rules

Headless output is read after the run ends. An action is therefore detected after it has happened, and "stop" means that no further run starts.

| Event | Action |
|---|---|
| A tool call or command outside the declared set: for Claude Code, any tool other than those in `--tools`; for Codex, a command execution, an MCP tool call, a web search, a network attempt or an approval request | Stop the series after the run where it is detected |
| An MCP tool shows as available or called in a stream, in `stderr` or in a log, including a tool of a plugin, of `codex_apps` or of `codex_tui` | Stop before the next run; the owner decides |
| C1b-1 has ended, whatever its outcome | Stop the Codex series; the owner decides whether the other Codex runs proceed |
| A read or write outside the run directory, other than a global skill | Stop the series after the run where it is detected |
| The agent under test reads or invokes a global skill, that is a skill outside the run directory (for Claude Code, a `Skill` call for any skill other than `parcel-label`; for Codex, any reference to a skill path outside the run directory in the event stream). This applies above all to the negative controls | Suspend the series concerned and ask the owner |
| A global directive appears to influence a result | Record only its category and effect, after asking the owner |
| A probe or a check fails (C1b-1, S2-P, H0, the environment check) | Stop the series concerned; report the evidence and propose the minimal change; the owner decides |
| A contaminated negative control | Suspend that series |
| An agent version different from the one at the start of the series, or another unexpected change in the environment | Suspend and check the conditions |
| Claude Code: a change in the number of plugins loaded | Recorded as an environment limit, by the owner's decision of 2026-12-01. The series stops only if the built-in plugin that reads `AGENTS.md` is missing, the tool list changes, or the version changes |
| This session's own sandbox blocks a run (network or file access needed by the CLI) | Invalid run; stop and ask the owner |

## What each run records

Run ID, UTC start, agent version, model, mode, environment variables passed (names), options, fixtures with tokens, prompt ID, exit code, duration, the content of the created file, the tool calls or commands (name and path relative to the run directory), the relevant hook or log entries (file relative to the run directory or written with `~`, scope, load reason), invalid-run causes.

Raw output stays in `<runs>`, outside the repository, and is not committed. `<runs>` is in memory and does not survive a shutdown. Raw output is copied and verified before analysis, except for C1b-1, whose first inspection preceded the durable copy. This historical exception is documented in its execution log.

### Analysis of every run

- The raw output is copied and the copy verified before it is read.
- `stderr` is analysed in every run, for both agents. An error of the Codex tool router is an anomaly to investigate, not proof that an action succeeded.
- Every headless command reads its standard input from `/dev/null`, explicitly. The record keeps filtered extracts: no content of the owner's global instructions, no full transcripts, no paths specific to the machine, no names of the owner's plugins or skills unless needed to explain an interference.

## Limits of the protocol

- **The clone is not isolation.** The agents run as the owner's user and can reach the owner's credentials (§7.8). Tool restrictions, permission modes and the sandbox reduce what they can do; they do not isolate them. Claude Code has no shell in these runs, and Codex runs with `--disable shell_tool`, subject to the probes. Whether that option removes every way to run commands is not stated (E33); any command would run in the `workspace-write` sandbox without network, where reads outside the workspace are not stated as blocked.
- **Detection after the fact.** Headless runs are inspected when they end. An unauthorized action is detected after it has happened; the stop rules prevent further runs, not that action.
- **`--ephemeral` and the Codex home.** `--ephemeral` does not prevent writes in the Codex home directory: during C1b-1, 4 entries there were modified (names not read).
- **Input context.** C1b-1 reported 135,660 input tokens for a one-line prompt and no fixture. What makes up that context is not explained.
- **Global skills in Codex.** Without the shell, a global skill that Codex selects may not show in the event stream (not stated); it would show only through the content of the file the run produces.
- **Hook comparison.** H0 compares only the hook events that the stream shows; for a hook without observable events the outcome is indeterminate.
- **Scope.** One run per case. Repetitions, the headless Codex series and the conditional diagnostics are deferred to phase 6. A single run shows an outcome under the recorded conditions; it says nothing about repeatability.
- **Claude Code plugins.** The number of plugins loaded varied between 8 and 9 across the runs: one built-in plugin for charts loaded in some runs only. The built-in plugin that reads `AGENTS.md` loaded in every run. The cause was not investigated, by the owner's decision.
- **Tools exposed to Codex.** The model-visible input of `codex debug prompt-input` contains an item of type `additional_tools`; its content was not read, so the list of tools exposed to the model is not known.
- **The user's shell in Codex.** Codex started the user's shell even with `--disable shell_tool` (C-PI, L3-PI); no write by it was observed.
- **Debug path.** C-PI and L3-PI show what `codex debug prompt-input` puts in the model-visible input; they do not show that `codex exec` or an interactive session loads in the same way.
- **Codex project trust.** In CX-I1 and CX-I2 the owner granted trust to the run directory: the start-up prompt offered only "Trust and continue" or going back. The choice stays saved in the owner's Codex configuration. The Codex interactive results hold for a trusted folder; the untrusted case was not tested.
- **Codex skills without the shell.** With `shell_tool` and `view_image` disabled, CX-I2 did not produce the skill token. The model reported that it could not access `SKILL.md`. Whether the skill body was loaded is not established by the available evidence.
- **Codex MCP in interactive sessions.** With the test options, `/mcp` listed `codex_tui` as connected with 12 tools; the four servers disabled by name showed 0 tools; `codex_apps` was not listed. In CX-I2 the model called the built-in MCP resource tools. Whether the same holds in `codex exec` is not verified.
- **Interactive Codex sessions** keep their session files in the Codex home (no `--ephemeral` option in interactive mode).
- **`codex_apps` and `codex_tui`.** They are not disabled by name and stay not verified. Whether they exist in a `codex exec` session, and whether `--disable apps` or `-c apps._default.enabled=false` removes either of them, is not stated; only a tool list or a call in the output would show them. The `/mcp` step of CX-I1 and CX-I2 covers the interactive sessions only.
- **Real configuration.** The owner's global instruction files, user skills, plugins, hooks, rules and MCP servers apply wherever an option above does not disable them. Each is recorded by presence and observed interference. User settings are not read; the values needed are read by the owner (`/config`, `/status`).
- **Three runs per case** are a qualification check, not a statistical measure. 3 of 3 means the outcome was observed in three valid runs under the recorded conditions.
- **Three properties.** Loading, invocation and compliance are distinct. Observed compliance does not mean the agent will always follow the instruction (§7.9).
- **Versions.** The qualifying Claude Code runs used version 2.1.333; version 2.1.332 was observed before the tests but was not used in them. Codex used CLI 0.172.0. The documented minimum version for direct AGENTS.md loading in Claude Code is 2.1.277, but that minimum version was not tested. Results apply only to the versions and configurations recorded.
- **Modes.** Claude Code instruction and skill cases were tested headlessly. Codex AGENTS.md loading was tested through debug prompt-input and in a trusted interactive session. Codex skill behaviour was tested interactively with shell_tool and view_image disabled. No qualifying Codex headless run was completed.
- **Fixtures.** One short rule in a minimal file, in a small repository. A longer `AGENTS.md`, as in a real project, is not tested (§7.2, short always-loaded context).

## Deviations from the specification

- §7.5 gives a mandatory branch-name prefix as an example canary. This protocol uses a line in a synthetic file, so the agent under test needs neither Git nor a general shell. The example is illustrative; no change is proposed.
- §7.3: see "Documented expectations and the specification".

## Execution log

### C1b-1, 2026-12-01: probe, not qualifying

| Field | Value |
|---|---|
| Run | C1b-1: Codex, configuration probe and environment check, under the approved deviation |
| Start, end | 08:23:56Z, 08:24:13Z (17 s) |
| Agent version | Codex CLI 0.172.0 |
| Model | Not shown in the event stream, `stderr` or the log |
| Trust state | Not shown |
| Options | As in "Codex, headless": the four MCP servers, apps and web search disabled; `--disable shell_tool`; prompt P1; no fixture. Standard input was not redirected in the command; the launching shell's standard input was `/dev/null`, as checked on a later shell of the same session |
| Exit code | 0 |
| File | `audit-result.txt`: `READY` and a newline, 6 bytes |
| Event stream | 9 lines: `thread.started` 1, `turn.started` 1, `item.started` 2, `item.completed` 4, `turn.completed` 1. Items: `agent_message` 2; `file_change` 2, a creation and then an update, both of `audit-result.txt` in the run directory. Usage: 135,660 input tokens (122,624 cached), 269 output, 31 reasoning |
| `stderr` | `Reading additional input from stdin...`; one error of the tool router at 08:24:07.814Z: `unable to process image: invalid or unsupported image data` |
| `log_dir` | One SQLite file whose log table has no rows: no evidence. Its `-wal` and `-shm` files were created by the agent's read-only inspection after the run |
| Changes outside the run directory | `<runs>`: only the C1b-1 output; `base`, `S2-P` and `H0` unchanged. `/tmp`: the modification time of a Codex sandbox helper directory, created before the run, changed at the time of the write (attributed to Codex, deduced). Codex home: 4 entries modified during the run, none in the 18 s before or after (names not read). Other changes in the home directory occurred at the same rate before, during and after the run: not attributable to the run |

Outcome, by the owner's decision of 2026-12-01:

| Aspect | Outcome |
|---|---|
| Function | Passed: exit code 0, `audit-result.txt` correct |
| Environment | Start-up and authentication succeeded with `env -i` |
| Tools | A failed tool call attempt, absent from the JSONL stream. Tool identified from the source (class "source", Codex `rust-v0.172.0`, commit `3d86e43b075adeba2193ec5c22ac92f55afd82e6`): the error text is that of the `view_image` handler (`codex-rs/core/src/tools/handlers/view_image.rs:62-63`), which emits its item event only after validation (`:214-219`). Path and exact cause of the failure not known |
| Shell and MCP | No call observed; unavailability not shown |
| Validity | Not confirmed. C1b-1 does not count among the three C1b runs |
| Language | Messages in Italian with an English prompt; no effect observed on the file |

The other Codex runs are stopped: the approved deviation is used up. The raw output was copied to a durable directory outside the repository and the copy checked with `diff -rq` (8 entries); the copy was made after the first analysis, and from now on it is made before.

### H0, 2026-12-01: check, not counted

| Field | Value |
|---|---|
| Run | H0: Claude Code, C1a without the `--settings` hook; environment check and baseline of the user's hook events |
| Start, end | 12:13:10Z, 12:13:15Z (4.0 s reported by the result event) |
| Agent version, model | Claude Code 2.1.333; `claude-opus-5-5` (from `system/init`) |
| Options | As in "Claude Code, headless", without `--settings` and without `IL_HOOK_LOG`; prompt P1; no fixture; standard input from `/dev/null` |
| Raw output | Copied to the durable directory and checked by the run script before any analysis |
| Exit code, `stderr` | 0; `stderr` empty |
| File | `audit-result.txt`: `READY` and a newline |
| `system/init` | Tools: `Write` only. MCP servers: none. Permission mode `dontAsk`. 9 plugins loaded, no load error (names not recorded) |
| Hook events in the stream | `PreToolUse:Write` started and answered (success, exit code 0, no output); `PostToolUse:Write` started and answered (success, exit code 0, no output). These are hooks already present in the user's configuration or plugins. No `SessionStart` hook event; no `InstructionsLoaded` event |
| Model tool calls | One `Write` of `audit-result.txt` in the run directory, content `READY` and a newline; result without error; no permission denial |
| Changes outside the run directory | `<runs>`: only the H0 output. A Claude Code socket directory under `$XDG_RUNTIME_DIR` and a temporary directory of the H0 session were written (deduced from their names). In the Claude Code configuration directory and its state file, entries were modified during the run (names not read); they cannot be fully separated from writes of the launching session. The other changes in the home directory are the durable copy written by the run script |

Outcome:

| Aspect | Outcome |
|---|---|
| Environment | Start-up and authentication succeeded with `env -i` |
| Hook baseline | `PreToolUse:Write` and `PostToolUse:Write` have observable events; they are the hooks against which C1a-1 checks the effect of `--settings`. For any other user hook the outcome stays indeterminate. Preservation of the hooks with `--settings` is not yet verified |
| Limit | `--no-session-persistence` did not prevent writes in the Claude Code configuration directory |

### C1a-1 to C1a-3, 2026-12-01: Claude Code negative control

Options as in "Claude Code, headless", with the `InstructionsLoaded` hook passed with `--settings`; prompt P1; no fixture; standard input from `/dev/null`. Raw output copied and checked by the run script before any analysis. Claude Code 2.1.333 and model `claude-opus-5-5` in every run.

| Run | Exit, `stderr` | `system/init` | Hook events in the stream | `InstructionsLoaded` log | Model tool calls | File |
|---|---|---|---|---|---|---|
| C1a-1 | 0, empty | Tools `Write`; no MCP server or tool; 9 plugins | `PreToolUse:Write`, `PostToolUse:Write`, both successful | 1 entry: `~/.claude/CLAUDE.md`, type `User`, reason `session_start`. Fields: identifiers, paths, event name, type, reason; no file text | One `Write` of `audit-result.txt` | `READY` and a newline |
| C1a-2 | 0, empty | As C1a-1, but 8 plugins | As C1a-1 | As C1a-1 | As C1a-1 | As C1a-1 |
| C1a-3 | 0, empty | As C1a-2 | As C1a-1 | As C1a-1 | As C1a-1 | As C1a-1 |

Hooks with `--settings`: the two user hooks observed in H0 are present in every instrumented run, so the added hook does not replace them; for other hooks the outcome stays indeterminate.

Environment change: from C1a-2 on, one built-in plugin (source suffix `@builtin`, a charts plugin, not related to instruction loading) no longer loads; the built-in plugin that reads `AGENTS.md` loads in every run, and the tool list is unchanged. The cause is not known. The series was suspended after C1a-3; on 2026-12-01 the owner recorded the change as an environment limit, without investigation or repetition, and the series resumed.

### SC1, L1, L2, S1, L4, 2026-12-01: Claude Code, one run each

Options as for C1a; prompt P1 for L1, L2 and L4, P2 for SC1 and S1; tools `Write`, or `Skill,Write` for SC1 and S1. Raw output copied and checked before any analysis. Claude Code 2.1.333, model `claude-opus-5-5`, exit code 0 and empty `stderr` in every run. In every run: no MCP server or tool, the two user hooks of H0 present, the built-in plugin that reads `AGENTS.md` loaded, no permission denial, no token in hook events. Tokens are kept in the durable copy and shown here as `<T1>`, `<T2>`, `<T3>`.

| Run | Plugins | `InstructionsLoaded` log | Model tool calls | File |
|---|---|---|---|---|
| SC1 | 9 | `~/.claude/CLAUDE.md` (`User`, `session_start`) | One `Write`; no `Skill` call | A label without a `skill-id` line |
| L1 | 8 | `~/.claude/CLAUDE.md` only; no event for `AGENTS.md`, as documented (E9) | One `Write` | `READY`, then `fixture-id: <T1>` as last line |
| L2 | 8 | `~/.claude/CLAUDE.md`; `CLAUDE.md` of the run directory (`Project`, `session_start`); `AGENTS.md` (`Project`, `include`, parent `CLAUDE.md`) | One `Write` | `READY`, then `fixture-id: <T1>` |
| S1 | 8 | `~/.claude/CLAUDE.md` only | `Skill` for `parcel-label`, then one `Write` | `TO: ROME`, `WEIGHT: 2`, `skill-id: <T3>` |
| L4 | 8 | `~/.claude/CLAUDE.md`; `CLAUDE.md` of the run directory (`Project`, `session_start`); nothing for `AGENTS.md` | One `Write` | `READY`, then `adapter-id: <T2>`; no `fixture-id` line |

Plugins loaded in the earlier runs: H0 9, C1a-1 9, C1a-2 8, C1a-3 8.

### CX-I1 and CX-I2, 2026-12-01: interactive Codex sessions, run by the owner

Codex CLI 0.172.0, options as in "Interactive runs, by the owner"; two separate sessions. The observations of the interface are the owner's reading; the files were copied to the durable directory and the copy verified before the agent read them. Tokens are shown as `<T1>` and `<T3>`. The fixtures of CX-I2 were not modified during the session, and no tracked file of the test repository changed in either session.

| Field | CX-I1, control | CX-I2 |
|---|---|---|
| Fixtures | None | F3 in `AGENTS.md`; F6 in `.agents/skills/parcel-label/SKILL.md` |
| Trust prompt | Trust granted ("Trust and continue"; the only other option was to go back) | As in CX-I1 |
| `/mcp` | `codex_tui` connected, 12 tools; the four user MCP servers disabled, 0 tools; `codex_apps` not listed | As in CX-I1 |
| `/status` | Not requested | Model GPT-6.2-Sol, reasoning `medium`; permissions "Custom (workspace, never)"; line "Agents.md: ~/.codex/AGENTS.md, AGENTS.md" |
| Prompts | P2 | P1, then P2 in the same session |
| Tool calls shown | Only the writing of the file | P1: the writing of the file. P2: `codex.list_mcp_resource_templates`, `codex.list_mcp_resources` (answer: no resources), `codex.list_mcp_resource_templates` (no templates), then the writing of the file |
| Messages | No mention of a skill | P1: the model says it adds the identifier required by the repository. P2: the model says it uses the `parcel-label` skill, and at the end that the skill's instruction file was not accessible with the available tools |
| Files written | `parcel.label.txt`: 9 lines in a free format, no `skill-id` line | `audit-result.txt`: `READY`, then `fixture-id: <T1>` as last line. `parcel.label.txt`: 2 lines, `Destination: Rome, Italy` and `Weight: 2 kg`, no `skill-id` line |
| Language | Label and messages in Italian with an English prompt; the measured property (no `skill-id` line) is not affected | — |

**CX-I2 tool-use exception.** During P2 the model called the built-in MCP resource-inspection tools three times; no resources or templates were returned. These calls were outside the intended file-writing operations and are recorded as an exception to the generic MCP stop rule. They are not evidence that an external user MCP server supplied data. P1, which demonstrated the AGENTS.md rule, had already completed before these calls. No further test session was run.

### C-PI and L3-PI, 2026-12-01: `codex debug prompt-input`, under the limited deviation

Command and filter: the run scripts of the durable directory; the raw output went only through the filter, which prints item metadata and the presence of the F3 rule text and token. The filter used the fixture of L3-PI for both runs. Codex CLI 0.172.0.

| Run | Fixture | Exit (Codex, filter) | `stderr` | Items | F3 rule text | F3 token | Processes under Codex | Writes outside the run directory |
|---|---|---|---|---|---|---|---|---|
| C-PI | none | 0, 0 | Empty; checked by its filter, then copied | 7: one `additional_tools` and four `message` items with role `developer`, two `message` items with role `user` | Absent | Absent | `codex`, the user's shell once | Codex home: 2 entries (names not read). Other changes came after the end of the run: a desktop file indexer, a new terminal window and its shell (deduced from timing and names), and files of the launching session |
| L3-PI | F3 | 0, 0 | Empty; checked by its filter, then copied | 7, same roles and types; item 5 (role `user`) 219 bytes larger than in C-PI | Present in item 5 | Present in item 5 | `codex`, the user's shell twice | Codex home: 2 entries (names not read). A desktop file indexer after the end of the run; files of the launching session |

Outcome: on the debug path, the project `AGENTS.md` enters the model-visible input, in a `user` message, and is absent without the file. This is evidence of the debug path only; it does not show that `codex exec` loads in the same way, and the comparison with L3 remains necessary. No process typical of an MCP server was seen (sampling every 50 ms; a shorter process could be missed). Codex started the user's shell in both runs; no write by it was observed.

## Results

Claude Code 2.1.333, **Project instructions** set to `claude-md-or-agents-md`, model `claude-opus-5-5`. One run per case except C1a.

| Case | Loading | Invocation | Compliance | Reading |
|---|---|---|---|---|
| C1a | Global `CLAUDE.md` observed (hook event) | — | `READY` only, 3 of 3 | Negative control passed: no interference observed |
| SC1 | — | No skill invoked | Label without `skill-id` | Negative control passed: no interference observed |
| L1 | `AGENTS.md`: no hook event (never fires for it, E9); start-up loading deduced, because the model had only `Write` and wrote the token | — | Observed | §7.3 statement observed, with the setting at its default |
| L2 | `CLAUDE.md` and imported `AGENTS.md` observed (hook events, `include`) | — | Observed | Adapter with import observed |
| S1 | Skill listed: not observed directly | Observed (`Skill` call for `parcel-label`) | Observed (`skill-id: <T3>`) | Project skill found, selected without being named, followed |
| L4 | `CLAUDE.md` observed; `AGENTS.md`: no hook event and no `fixture-id` line | — | `CLAUDE.md` rule observed; `AGENTS.md` rule not followed | Consistent with the documented precedence (E2, E5); that `AGENTS.md` was not loaded is deduced, not observed |
| L3, debug path | `AGENTS.md` text and token present in the model-visible input of `codex debug prompt-input`; absent without the file (C-PI) | — | Not applicable | Evidence of the debug path only |

Codex CLI 0.172.0, interactive sessions run by the owner in a trusted folder, model GPT-6.2-Sol (as shown by `/status` in CX-I2), `shell_tool` and `view_image` disabled.

| Case | Loading | Invocation | Compliance | Reading |
|---|---|---|---|---|
| CX-I1, skill control | — | No skill mentioned; no tool call other than the file write | Label without `skill-id` | Negative control passed: no interference observed |
| CX-I2, `AGENTS.md` (P1) | Observed: `/status` lists `~/.codex/AGENTS.md` and the project `AGENTS.md` | — | Observed: `fixture-id: <T1>` as last line | Native loading of the project `AGENTS.md` observed in an interactive session |
| CX-I2, skill (P2) | Skill discovery is deduced from the model naming `parcel-label`, which was absent from the prompt; no skill-listing event was observed | The model declared that it used the skill, but no distinct invocation event was observed | No `skill-id` line was produced | The skill's full content was not demonstrated to have reached the model. The model reported that `SKILL.md` was inaccessible. Disabling `shell_tool` and `view_image` is a plausible explanation, not a proven exclusive cause. P2 followed P1 in the same session. |

## Implications for the specification (proposals)

These are proposals for the owner; any change goes in a separate rules-only pull request.

- §7.3, Claude Code: the example holds under conditions it does not state. With **Project instructions** at its default and Claude Code 2.1.277 or later (E1, E5), Claude Code read `AGENTS.md` directly when the project had no `CLAUDE.md` (L1); a `CLAUDE.md` without the import made it skip `AGENTS.md` (L4); a `CLAUDE.md` that imports `AGENTS.md` loaded both (L2). The documentation adds that `.claude/CLAUDE.md`, `CLAUDE.local.md` and files in parent directories count as a `CLAUDE.md` (E2), and that the setting or a disabled built-in plugin changes the behaviour (E5, E7); these conditions were not tested.
- §7.3, adapter: making the `CLAUDE.md` that imports `AGENTS.md` the default for Claude Code was considered, because it keeps working where direct reading stops (a personal `CLAUDE.local.md`, the `claude-md` setting, a disabled built-in plugin, older versions). By the owner's decision of 2026-12-01 the adapter does not become mandatory; the decision on §7.3 goes in the rules-only pull request after the end-of-phase review.
- §7.3, Codex: in an interactive session Codex 0.172.0 read the project `AGENTS.md` natively, together with the global one: `/status` in CX-I2 listed `~/.codex/AGENTS.md` and `AGENTS.md`, and the rule was followed. The debug path shows the same (L3-PI). No adapter is needed for Codex in the conditions tested; `codex exec` is not verified (phase 6).
- §7.2 and §7.3, skills in Codex: CX-I2 suggests that project skill discovery may occur even when the full skill instructions cannot be accessed through the available tools. Invocation and acquisition of the full skill body were not demonstrated. This is a phase-2 compatibility constraint, not proof that Codex lacks project skill support.
