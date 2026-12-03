# Methodology core

The core holds the parts of the methodology that hold for every project, whatever its programming language, AI agent, platform or tools. It derives from §2.1 of the specification (`docs/methodology/specification.md`); where this text and the specification differ, the specification prevails. Section numbers refer to the specification.

## Three levels

| Level | Content | Variability | Where it lives |
| --- | --- | --- | --- |
| Invariant principles | Quality goals valid for every project | Do not change between projects | [`principles.md`](principles.md) |
| Practice catalogue | Techniques applicable according to context | Selected per project and per change | [`catalogue.md`](catalogue.md) |
| Replaceable tools | AI agents, platforms, tech packages, test runners, scanners | Replaceable without changing principles and practices | Outside the core, in adapters and tech packages |

Principles describe **goals**, not procedures: a procedure enters the principles only if it is the only way to reach the goal.

## Files

- [`principles.md`](principles.md): principles P1–P13 (§2.2).
- [`catalogue.md`](catalogue.md): the practice catalogue, with a stable identifier for each practice, for use in the decisions file (§2.3).
- [`language.md`](language.md): the language convention of the methodology's artifacts (§5.4).
