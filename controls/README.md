# controls

Controls of the methodology for other projects: git hooks, CI workflow templates and the template
of the short `AGENTS.md`. The bootstrap command, not yet built, is meant to install them in a
project. They are product content and do not run in this repository (`AGENTS.md`, "What lives
where").

| Path | Content |
|---|---|
| `workflows/secret-scan.yml` | Push-triggered advisory secret-scanning job: reports findings but does not prevent pushes or guarantee merge blocking; see the workflow header for coverage limits. Part of the minimum threshold (specification §6.4, step 3); in a project it goes to `.github/workflows/` |
