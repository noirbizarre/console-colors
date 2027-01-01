# Architecture Decision Records

An Architecture Decision Record (ADR) states one decision about the architecture of `console-colors`, why it was taken
and what follows from it.
A contributor who wants to change that behavior reads the ADR first, to compare the change with the original reasons.

The [README](../../README.md) and the [API documentation](https://docs.rs/console-colors) describe the current behavior.
When an ADR and these documents differ, they are correct about the behavior.

## Index

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](0001-terminal-color-detection-strategy.md) | Detect colors from the environment, in a fixed order of precedence | Accepted |
| [0002](0002-no-runtime-dependencies.md) | Have no runtime dependencies | Superseded by [0008](0008-optional-clap-feature.md) |
| [0003](0003-color-choice.md) | Record a color choice for the process, and accept one for a single call | Accepted |
| [0004](0004-windows-console-ansi-activation.md) | Enable ANSI sequences in Windows consoles during stream detection | Accepted |
| [0005](0005-detection-context.md) | Describe the inputs of a detection with a `Context` | Accepted |
| [0006](0006-no-terminfo.md) | Do not read terminfo to detect colors | Accepted |
| [0007](0007-no-terminal-query.md) | Do not query the terminal to detect colors | Accepted |
| [0008](0008-optional-clap-feature.md) | Have no dependencies by default, and accept `clap` as an optional one | Accepted |

## When to write an ADR

Write an ADR for a decision that has lasting consequences, including a decision not to do something.
Routine implementation details and individual bug fixes do not need one.

## Format

The format is inspired by [MADR](https://adr.github.io/madr/). Each ADR has these sections:

- Status: the status of the ADR, and the date of the decision.
- Context: the problem, and the constraints at the time of the decision.
- Decision: what was decided.
- Consequences: what follows from the decision, including its costs.
- Alternatives considered: the other options, and why they were not chosen.
- Later changes and clarifications: what changed after the original decision. Leave it out when nothing changed.

Link to the issues, pull requests and commits that the ADR relies on.
When the reason for a decision or for rejecting an alternative was not written down, say so.

## Numbering

Name each file `NNNN-short-title.md`, with the next number in the sequence.
A number is never used again, even when its ADR is replaced.

## Lifecycle

| Status | Meaning |
| --- | --- |
| Proposed | The decision is under discussion |
| Accepted | The decision applies |
| Deprecated | The decision no longer applies, and no ADR replaces it |
| Superseded | Another ADR replaces the decision, and the status links to it |

The Context, Decision and Alternatives sections of an accepted ADR keep what was known when the decision was taken.
Record a clarification or a small change under "Later changes and clarifications".
Write a new ADR when the decision itself changes, and mark the old one as Superseded.
