# Practice catalogue

From §2.3 of the specification (`docs/methodology/specification.md`); where this text and the specification differ, the specification prevails. Section numbers refer to the specification.

No practice in the catalogue is mandatory in itself. Section 6.3 requires **results** (general guarantees and specific activities); a practice is one way to obtain them, chosen per project and per change. For example, STRIDE is one way to carry out the proportionate threat analysis required by 6.3.

A practice is selected per project. Once adopted, its controls and blocking rules bind like any other (6.3). Each practice has a stable identifier for use in the decisions file.

| Identifier | Practice | Useful when | Main cost or limit |
| --- | --- | --- | --- |
| `bdd` | BDD (Gherkin scenarios) | Behavior must also be read by non-developers | Scenarios to maintain; superfluous for libraries and internal tools |
| `tdd` | TDD | Logic with rules and edge cases | Process discipline that cannot be verified by itself |
| `full_mutation_testing` | Full mutation testing | Critical parts, to measure the effectiveness of all tests | Slow; run periodically, not on every PR (6.1) |
| `domain_driven_design` | Domain-Driven Design | Complex domains with many business rules | Disproportionate for CRUD and simple tools |
| `hexagonal_architecture` | Hexagonal architecture (ports and adapters) | Rich domain logic and several external integrations | Extra interfaces, useless in simple systems |
| `fitness_function` | Fitness function | Important architectural properties, verifiable at reasonable cost | Cost of maintaining the check |
| `walking_skeleton` | Walking skeleton | Architectural decisions with high uncertainty | Initial code to keep clean |
| `spike_before_stub` | Spike on the real service before the stub | Integrations with available external services | Not applicable if the service is not yet available |
| `immutable_migrations` | Immutable database migrations after delivery | Projects with a database | Concerns only migrations already delivered |
| `threat_modeling` | Threat modeling (STRIDE) | Exposed systems or systems with sensitive data | Requires expertise; a reduced variant exists |
| `agent_isolation` | Effective agent isolation (7.8) | Agents working with real secrets or administrative privileges | Environment setup; in the first version optional and never recommended automatically |
| `sbom` | SBOM | A component inventory is needed for distribution, audits or vulnerability tracking | Artifact to keep current; signing only if required |
| `dast` | DAST | Applications or APIs reachable while running | Needs a running test environment and false-positive analysis |
