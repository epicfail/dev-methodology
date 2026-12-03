# Principles

From §2.2 of the specification (`docs/methodology/specification.md`); where this text and the specification differ, the specification prevails. Section numbers refer to the specification.

| # | Principle |
| --- | --- |
| P1 | Process rigor is proportionate to risk, assessed on the project and on each change |
| P2 | Tests of a behavior change are able to detect errors in the new code and are understandable to whoever reviews them. How this is verified is defined in 6.1; any derogation is recorded |
| P3 | Security is proportionate to the profile, with a minimum threshold that the methodology does not allow to be derogated |
| P4 | The methodology recommends; the final decision rests with the owner; approved decisions bind every agent and tool in the project |
| P5 | Guarantees do not depend on an agent's behavior: what must be respected is verified by controls outside the agent. Each guarantee states its technical preconditions and its limits |
| P6 | Every relevant rule states its foundation and a review condition; no rule relies on comparative metrics collected across one's own projects (details in 4.5) |
| P7 | Rules and decisions do not depend on a specific AI agent or platform |
| P8 | Requirements and completion criteria are explicit before implementation, to an extent proportionate to risk |
| P9 | Relevant architectural and technology decisions are motivated, with the rejected alternatives, and recorded in ADRs |
| P10 | Architecture is chosen according to context; intentional dependency management always applies, not a predefined architectural style |
| P11 | Simplicity in the code: no abstraction or dependency without a current need |
| P12 | Every change is traceable at least to the pull request that integrated it; when a work item exists, the PR links to it |
| P13 | Simplicity in the methodology: a new factor, value, rule, criterion or check is introduced only if its absence would prevent an adequate risk assessment or could lead to a significantly wrong decision. An observable characteristic does not necessarily become a factor; an edge case does not necessarily justify a category; an automatable check is not necessarily mandatory; details are decided in the right phase |
