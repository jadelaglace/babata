# Design standards

Start with the decision the reader or operator needs to make. Identify what
they must notice first, what they need to compare and what can wait. If the
direction is open, compare sourced examples against those needs. Mark which
choices are exploratory, proposed or adopted.

## Write an observable rule

Name the condition, the required behavior and a case that would expose a
failure. Use the project's actual values, semantic tokens, component variants
or native styles. If the project leaves a choice open, give a concrete
proposal and its rationale. Keep the rule with the design it governs.

For existing rules, run the project's token or style checks against the
adopted version. Verify that references resolve in each affected theme.
Check the declared token as well as the rendered value. A fallback can
hide a missing token. Judge whether the role fits the intended emphasis.

| Decision | Specify where relevant |
| --- | --- |
| Hierarchy and copy | Reading order, heading levels, action labels, status language and where to find supporting evidence. |
| Typography and layout | Type styles and script fallbacks, line spacing, grid, padding, alignment and how content wraps, reflows or continues on another page. |
| Color and imagery | Semantic roles, contrast target, cues beyond color, crop boundaries, captions, labels and source credits. |
| Interaction | Control names, keyboard operation, focus placement and return, feedback, motion and reduced-motion behavior. |

For a component, describe which parts persist and which change as data or
actions move through supported states. Cover empty, loading, disabled, error
and success states where they occur. Tie feedback to the actual outcome.
Describe what moves at narrow widths or increased text sizes and which
information must remain visible.

For example, people comparing failed uploads need to distinguish files with
similar names. On a narrow screen, let the name wrap and move Retry below
the error in the same row group. Give each Retry control an accessible name
that includes the filename. Check with two names that differ only at the end.

## Make a template reusable

Define fixed structure, required and optional slots, supported sizes and
variants. Give each variable slot a content limit or overflow behavior.
Specify what replaces an empty value and when an optional region disappears.
Use real components, document styles or slide masters so changes propagate.
Where a schema or master defines required slots, check populated instances
against it. Inspect how their content reads together at the intended size.

For example, a report figure keeps its caption and source with the figure.
The image and caption vary. An optional commentary block can flow to the
next page. Try a tall figure, a long translated caption and no commentary.
If the group cannot fit, use an approved full-page layout or flag the limit.

Record the adopted version, affected consumers and any scoped exception
with its reason. When a rule changes, identify which instances need updating
and which examples will demonstrate the change.
