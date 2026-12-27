# Visual verification

Identify the delivered version, content, applicable standard or template
version and intended viewing conditions. Choose cases from the task, changed
areas and likely failure points. State what should happen in each case.
Record the viewer or device, size and state with the evidence.

## Measure what the tools can establish

Use project or platform checks that match the adopted standard. Record the
tool, target and result. Without a target, report the value without a verdict.

| Check | Tool evidence | Inspect directly |
| --- | --- | --- |
| Contrast | Measure the ratio in the affected state with an inspector or a matching rule such as axe-core's `color-contrast`. | Confirm the color pair. Investigate inconclusive results over images. |
| Links | Validate destinations and fragments in the delivered file. | Follow required links as the intended reader and confirm the evidence is relevant. |
| Tokens | Resolve references in the active theme and check computed styles for fallbacks. | Judge hierarchy and status clarity. |
| Templates | Check slots and variants against the schema or master. | Inspect content fit and reading order. |

## Inspect the delivered medium

- **Web or app.** Open the affected view at supported sizes, including where
  the layout changes. Try relevant extremes such as long localized labels,
  large text, empty results and dense data. Exercise the task through loading,
  failure, recovery and completion where supported. Check that the visible
  state agrees with the observed outcome.
- **Document or PDF.** Inspect the affected pages in the native viewer and
  the requested export when both are in scope. Check page breaks, table
  continuation, font substitution, margins and captions. Inspect neighboring
  pages when text moves.
- **Slides.** View the affected slides at presentation size and inspect any
  requested export separately. Check label legibility, reading order, crops
  and whether overlays or animations hide information in a static export.
- **Diagram, image or template.** Inspect the final crop at intended size.
  Trace labels and connectors to their subjects. For templates, render
  populated variants with realistic content, including optional slots omitted.
  Use enhanced diagnostic views only to investigate defects.

Compare required content with the source. Check whether a reader can find
the next action, distinguish missing data from a real result and reach the
correct evidence.

## Check behavior and accessibility

Complete the affected path with the keyboard. Observe focus visibility,
order, activation, dismissal and focus return. Inspect accessible names,
roles and state changes with the platform's accessibility tools. Check
reflow and reduced motion where applicable.
Limit conclusions to the criteria actually tested.

## Report and recheck

Tie each conclusion to a measurement or direct observation. For defects,
give the location, state, expectation, impact and evidence pointer.
For example, after an upload fails, keyboard focus skips Retry and moves
to the footer. The user cannot retry without a pointer. Include the tested
build and focus trace with that finding.

Fail the affected check for missing or clipped required content, unreadable
labels, unreachable controls, broken required links or misleading status.
Mark skipped or inconclusive cases as unverified and name the missing evidence.
Source inspection can flag risks. A screenshot can establish visible layout
in that view. Neither proves keyboard operation or successful recovery.

In review-only work, stop at findings. For an authorized repair, correct
the cause or identify the responsible owner. Reopen the changed output and
repeat the failed case and affected adjacent cases. Preserve the before
and after evidence. Report visual and interaction results separately and
leave the overall review open while required checks lack evidence.
