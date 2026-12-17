---
name: babata-architecture
description: Define or review software architecture when work affects module responsibilities, dependencies, interfaces, data ownership or system-wide constraints.
metadata:
  version: "0.1.1"
---

# Babata Architecture

Turn an adopted product goal into the smallest useful technical contract. Work
directly by default; use the target repository's existing requirements,
acceptance and architecture authority. This Skill is portable and does not
assume a Babata checkout, directory layout, language or runtime.

## Scope

Read only the requirements, acceptance, current architecture and applicable
UI/UX constraints needed for this decision. Identify whether the task is
analysis, design, review, verification or implementation preparation. Return
product conflicts to the requirement owner; routine reversible technical choices
need no extra approval.

## Decision

Map affected outcomes, callers and boundaries. Reuse existing capabilities.
Add a service, repository, protocol or abstraction only when actual callers,
lifecycle, ownership, authorization, recovery needs or measurements justify it.
For consequential choices, record the decision, material alternative, reason
and consequence.

## Contract

For each affected boundary define responsibilities, allowed dependencies,
inputs/outputs, identity and version, permitted writers, invariants, error and
authorization behavior, cancellation, retry/idempotency and recovery. Give
long-lived state and external operations explicit ownership and cleanup. Read
[contract boundaries](references/contract-boundaries.md) when this detail is
needed.

## Quality

When the decision affects performance, reliability, security, observability or
recovery, define the relevant targets with conditions and failure criteria.
Record an applicable threshold or mark it unresolved. Use
[architecture decisions](references/architecture-decisions.md) for significant
choices and consequences.

## Verify

Define boundary cases, expected results and required evidence before
implementation. Verify the implemented contract and distinguish fixture results
from evidence on an authorized external path. Use
[verification and data](references/verification-and-data.md) for case selection,
readback and recovery. Route findings to the owner of the affected boundary.

## Return

Return scope and identity, adopted contracts, decision tradeoffs, evidence-backed
functional/integration results, limitations and the responsible next action.
Use explicit `passed`, `failed`, `partial`, `skipped` or `blocked` where it
matters. Architecture does not claim code quality, visual acceptance or user
acceptance for another layer.
