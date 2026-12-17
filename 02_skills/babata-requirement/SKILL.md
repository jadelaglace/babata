---
name: babata-requirement
description: Maintain product intent, requirements, acceptance, authority and whole-outcome status. Use when a request changes product behavior, scope, acceptance, or its authority/evidence chain. Do not use for architecture, implementation, or UI/UX unless their result changes product scope or acceptance.
metadata:
  version: "0.1.1"
---

# Babata Requirement

Keep user outcome, product behavior, acceptance, authority, progress and evidence
distinct. Start from the goal and current project context; discover the target
repository's authority map rather than assuming Babata paths or schemas.

## Capture

Preserve new governing input before backward research or downstream edits. Classify
it as user intent, adopted requirement, open decision, working agreement or run fact.
Keep direct wording separate from interpretation and use the repository's existing
authority; do not create a parallel transcript or backlog for one request.

## Evidence

When an external fact or route affects a product decision, form the decision question
and use the available research capability. Separate fact, inference, recommendation
and unknown. A search result, fixture or tool name does not prove a real route; read
[governance](references/governance.md) when ownership, provenance, security or
system boundaries are involved.

## Authority

### Source

Read only the current sources needed for the decision. Keep user intent, current
interpretation, adopted choices and external advice distinct; one fact has one
primary authority, and the latest explicit user direction wins conflicts.

### Ask

The user owns goals, priorities, value tradeoffs, success criteria and final
acceptance. Infer from context and handle routine reversible details without
interrupting. Ask early when unresolved ambiguity could materially change outcome,
scope or decision ownership; continue safe independent work while waiting.

### Propagate

Update the authority whose meaning changed and only downstream records affected by
that meaning. Use [document-chain](references/document-chain.md) when creating,
moving, splitting, combining or renaming authorities.

## Orchestration

### Route

Default to direct execution. Delegate only when specialist or independent parallel
work materially helps; do not force a fixed multi-Agent pipeline. Pass the goal,
constraints, acceptance criteria and necessary context.

### Verify

Integrate delegated work and check its scope. Architecture, UI/UX, code-level and
whole-product acceptance are separate claims; a specialist return or passing test
does not prove the overall outcome.

## Closure

Report the highest evidenced state and remaining gap. Distinguish documented intent,
researched option, implementation, engineering verification, real-path proof,
user-visible outcome and user acceptance when material. Preserve partial, skipped,
failed and unknown results. Read [lifecycle](references/intent-plan-lifecycle.md)
for recovery and terminal cleanup.

## Editing

Update the highest relevant authority first, preserve unrelated ownership/history,
and propagate only real consequences. Validate changed artifacts and live claims in
proportion to risk; report changes, checks and material gaps. A delivery update does
not silently rewrite requirements or architecture.

For empty repositories, read [greenfield initialization](references/greenfield-init.md).
For substantial requirement changes, read [intent preservation](references/intent-preservation.md).
