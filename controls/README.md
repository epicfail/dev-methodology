# controls

Controls of the methodology for other projects: git hooks, CI workflow templates and the template
of the short `AGENTS.md`. The bootstrap command, not yet built, is meant to install them in a
project. They are product content and do not run in this repository (`AGENTS.md`, "What lives
where").

| Path | Content |
|---|---|
| `workflows/secret-scan.yml` | Secret-scanning job run on every push of a branch or tag, part of the minimum threshold (specification §6.4, step 3). In a project it goes to `.github/workflows/`. Its header states what it covers and its limits |
