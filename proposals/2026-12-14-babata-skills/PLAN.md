# Babata branded reusable Skills and Rust atoms

Status: requirement and architecture packages have been verified and installed locally
with user authorization. The remaining conversions and Rust work are staged below for
review. The source map identifies installed packages by version and file hashes. The
external source repository commit is unknown.

## Intent

Convert the four existing maintained Skills into four Babata branded, reusable Skills.
Babata names their shared working philosophy: clear responsibility, composable atoms,
agent native execution, and deterministic code where rules can be stated precisely.
The Skills remain usable in arbitrary repositories. They must not require a Babata
checkout, Babata specific paths, schemas, environment variables, or runtime state.

This is a conversion of the existing four Skills, not a new parallel set. Preserve their
capabilities and useful plans, remove duplication and mandatory ceremony, and keep each
Skill independently callable.

## Source crosswalk

| Existing source | Proposed public name | Main responsibility | Scope boundary |
| --- | --- | --- | --- |
| `product-docs` 1.0.12 | `babata-requirement` | User intent, requirements, acceptance, authority, delivery status and evidence | Does not own detailed architecture, implementation or visual acceptance |
| `architecture` 1.1.1 | `babata-architecture` | System boundaries, data ownership, interfaces, quality attributes and architecture decisions | Does not implement code or decide user value |
| `design-standards` 1.1.1 | `babata-uiux` | User facing design principles, interaction and visual standards, templates and actual output review | Does not own backend architecture or code level correctness |
| `code-quality` 1.1.1 | `babata-development` | Implementation, code review, code level verification and repair against adopted contracts | Does not redefine requirements, architecture or product acceptance |

The rename changes discovery identity. The first published Babata branded Skill versions
should start a new version line and record the exact source version and commit in the
lineage index. Keep old content recoverable through Git history; do not leave duplicate
old and new active entry points that compete for automatic routing.

## Shared MECE contract

| Skill | Trigger | Input | Output | Does not own |
| --- | --- | --- | --- | --- |
| `babata-requirement` | A request changes or needs requirements, product behavior, acceptance, authority, or whole outcome status | User wording, goal, current project context and relevant existing documents | Current requirement interpretation, open decisions, scope and observable acceptance | Low level architecture or implementation choices |
| `babata-architecture` | A decision changes system structure, module responsibility, data authority, interface or cross cutting quality constraint | Adopted goal and acceptance, current architecture, real technical and operational constraints | Owned boundaries, contracts, alternatives when consequential, failure and recovery behavior | Code changes and UI/UX approval |
| `babata-uiux` | A user facing interaction, visual language, reusable design standard, template or visual review is in scope | Goal, audience, content, medium, adopted standards and actual output | Applicable principles, rules or template; visual findings tied to inspected output | Internal data and writer authority; backend structure |
| `babata-development` | Code must be implemented, reviewed, repaired or validated | Adopted product, architecture and applicable UI/UX contracts; change scope and repository instructions | Code changes and code level evidence, limitations and return findings | Changing upstream contracts or claiming overall acceptance |

The four capabilities form a connected system, not a mandatory four step pipeline.
Use one Agent by default. Invoke another Skill only when its responsibility is affected
and its contribution is material. A receiving Skill checks results against its own
contract; code tests, architecture acceptance, UI/UX acceptance and user acceptance
remain separate claims.

### Pairwise boundary analysis

| Pair | Potential overlap | MECE ownership and handoff |
| --- | --- | --- |
| Requirement ↔ Architecture | Requirement may mention technical constraints; architecture may question feasibility or revise technical acceptance details | Requirement owns user value, product scope and user-visible acceptance. Architecture owns technical feasibility, system boundaries and functional-unit contracts. Architecture returns a constraint that changes product scope to requirement; requirement does not dictate low-level implementation |
| Requirement ↔ UI/UX | Both discuss user goals, usability and acceptance | Requirement owns user outcome and overall product acceptance. UI/UX owns visual/interaction principles and acceptance of inspected screens/artifacts. A visual defect returns to UI/UX; a conflict with intended user value returns to requirement |
| Requirement ↔ Development | Requirements often contain implementation hints; code changes can expose gaps in acceptance | Requirement owns the outcome, scope and acceptance. Development owns code-local decisions within adopted contracts. Development reports a contract conflict or missing acceptance upward; it does not silently redefine product behavior |
| Architecture ↔ UI/UX | UI/UX may imply navigation, states or performance constraints; architecture may limit presentation choices | UI/UX owns what a person sees/does and its observable quality. Architecture owns internal modules, data/write ownership and system interfaces. Feasibility crosses back to architecture; the desired user experience remains visible to UI/UX and requirement |
| Architecture ↔ Development | Both discuss interfaces, modules, performance and tests | Architecture owns system-level boundaries, contracts, non-functional targets and functional-unit/integration acceptance. Development owns implementation structure below those boundaries, code correctness, unit-level checks and repair. A material boundary change returns to architecture before silently changing the contract |
| UI/UX ↔ Development | Both touch components, accessibility, responsive states and visual defects | UI/UX owns the adopted rule and visual/interaction acceptance on actual output. Development owns implementing the rule and code-level behavior. Development returns rendered states and limitations; UI/UX inspects them and returns design defects for repair |

### Shared ownership rules

- Overall user goal, product scope and final acceptance have one owner: `babata-requirement`.
- Each specialist owns only its own evidence claim: architecture functional-unit/integration evidence, UI/UX actual visual/interaction evidence, development code-level evidence.
- The caller integrates returned work and checks the parent outcome; skill availability alone does not force a call or prove acceptance.
- Resolve routine reversible choices within each skill's domain. Ask the user when a remaining decision belongs to the user or materially changes scope/value; do not make all uncertainty a global approval gate.
- Repository lifecycle and Git authorization remain with the target repository's instructions and available delivery tools. The four Skills do not duplicate `babata-git`, `babata-ops`, or repository-specific recovery hooks.
- A capability atom can be implemented by any suitable language. Architecture defines its stable inputs, outputs, ownership and failure behavior; development selects and verifies the implementation language; UI/UX does not own backend contracts; requirement owns whether the capability serves the user goal.

Current finding: the four-way boundary is workable, with intentional cross-feedback at
the six pairwise seams above. There is no missing fifth Skill in the current scope.
The highest risk of duplication is acceptance wording; the ownership rules above keep
overall, functional-unit, visual and code-level claims separate.

## Preserve the completed product-docs modernization

Use `product-docs` 1.0.12 as the direct source for `babata-requirement`. Preserve its
six MECE modules and their most recent ownership boundaries:

| Module | Retained responsibility |
| --- | --- |
| Capture | Classify and preserve consequential incoming user intent in the correct existing role |
| Evidence | Research external facts or routes only when they affect a decision |
| Authority | Source owns provenance and ranking; Ask owns material user decisions; Propagate updates only affected downstream authorities |
| Orchestration | Route useful specialist work; verify the delegated result against its delegated scope |
| Closure | State the highest evidenced result and remaining gap; preserve the user's final acceptance authority |
| Editing | Update the highest affected authority, propagate actual meaning changes and validate proportionally |

Retain the interaction rule in Authority/Ask: infer from context first, handle routine
reversible choices without interruption, and ask early when unresolved ambiguity could
materially change outcome, scope or decision ownership. Keep the thin Route/Verify
orchestration and the simplified Closure/Editing split. Do not restore the removed
multi-agent rounds, lengthy source routing matrix or duplicated global ask rules.

The existing `quality-specialization-plan.md` and historical `skill-replication-plan.md`
remain lineage and evidence sources. Before editing, classify every remaining item in
them as completed, still useful, superseded or unverified. Preserve useful unresolved
work as a review item; do not replay completed work or silently promote old proposals
into the new contract.

## Source-map analysis

This snapshot was read from the installed `.agents` packages and the Babata checkout.
No Skill source in the separate `agent-skills` repository was read or changed for this
stage. Hashes below identify the currently installed `SKILL.md` files; package file
lists identify the support material that must be considered during conversion.

The installed `architecture` 1.1.1 entry has 126 lines / 7,378 characters and
`SKILL.md` SHA-256 `94DA4DBFE28E51281FF12BFBF08251B61CD57DB1AE885C49AC43EFF7DC632F24`.
Its package contains `agents/openai.yaml` and one 77-line / 5,022-character
`verification-and-data.md` reference. The exact external source Git commit remains
unknown; this is an installed-package snapshot, not a source-repository claim.

| Existing source content | Disposition for `babata-architecture` | Reason / new owner |
| --- | --- | --- |
| Purpose and functional-unit definition | Keep, compress | Core architecture role; a functional unit is a user-relevant responsibility, not a code-sized unit |
| Establish Scope And Authority | Keep as `Scope` | Read only relevant requirements, acceptance, architecture and applicable UI/UX; distinguish analysis/review/design; no assumed full PRD or Babata path |
| Design/Issue Contracts §1–2 | Keep as `Decision` | Map callers and boundaries; prefer existing capability; introduce abstractions only for demonstrated need; record consequential tradeoffs without option catalogues for trivial changes |
| Design/Issue Contracts §3 | Keep as `Contract` | Responsibility, dependencies, input/output, identity, writers, invariants, errors, cancellation and recovery are the core architecture deliverable |
| Design/Issue Contracts §4 | Keep, shorten under `Quality` | State only applicable measurable targets with conditions/failure criteria; no universal quotas |
| Design/Issue Contracts §5–6 | Split and compress | Verification cases belong under `Verify`; architecture review finds ownership/interface/failure/recovery gaps; detailed handoff forms are optional |
| Receive/Verify Functional Units | Keep as `Verify`, shorten | Preserve claim-matched evidence, real-path boundaries, repair routing and no false pass; remove repeated return wording |
| Return Upstream | Keep as `Return`, compress | Return scope, contracts, evidence, limitations and next owner; whole-product acceptance belongs to requirement |
| `verification-and-data.md` case selection and thresholds | Keep by progressive disclosure | Read only when designing verification; retain risk-based cases and denominator/condition requirements |
| `verification-and-data.md` identity, writers and recovery | Keep as general contract guidance | Preserve owner/writer, identity, readback, safe retry and recovery principles; do not prescribe storage layout or language |
| Video/conversation examples in the reference | Generalize or label as examples | They illustrate evidence mismatch but are domain-specific; they are not universal architecture behavior |
| `agents/openai.yaml` | Convert name and discovery text | Keep automatic invocation policy; do not imply a mandatory four-Skill workflow |

Candidate final entry structure: `Scope`, `Decision`, `Contract`, `Quality`, `Verify`,
`Return`. This is a conceptual organization, not a required six-step execution sequence.

| Current package | Version | Files | `SKILL.md` SHA-256 prefix | Support files |
| --- | --- | ---: | --- | --- |
| `product-docs` | 1.0.12 | 8 | `94D0414AA4776147` | `agents/openai.yaml`; `document-chain.md`; `governance-rules.md`; `greenfield-init.md`; `intent-plan-lifecycle.md`; `intent-preservation.md`; `quality-specialization-plan.md` |
| `architecture` | 1.1.1 | 3 | `94DA4DBFE28E5128` | `agents/openai.yaml`; `verification-and-data.md` |
| `design-standards` | 1.1.1 | 3 | `7D53BC35725DC9EC` | `agents/openai.yaml`; `visual-verification.md` |
| `code-quality` | 1.1.1 | 3 | `72C894CF05183B74` | `agents/openai.yaml`; `review-and-tests.md` |

The `.agents` trees contain 17 files total. No duplicate copies of these four package
names were found under `.codex/skills`. The Babata `02_skills/` tree currently contains
its domain skills and `00_specs`; none of the four proposed target names exists yet.
This supports adding the four canonical packages there rather than creating aliases
beside existing Babata skill folders.

Installed package inventory (`C:\Users\Aiano\.agents\skills`; SHA-256 captured for
the source-map baseline):

| Skill | Relative file | SHA-256 |
| --- | --- | --- |
| `product-docs` | `SKILL.md` | `94D0414AA4776147D2A389220FF93821E51484AAB7B71A8D8DA63DB0C4E05655` |
| `product-docs` | `agents/openai.yaml` | `097A91BE82175ED06B66C41B7326F16B7CBFAAA172AF79B6609E1997A6D137EF` |
| `product-docs` | `references/document-chain.md` | `D144F1FFED45D714FD16D5D5DB06074AA2018C1D425DA066002D577461BBA3CC` |
| `product-docs` | `references/governance-rules.md` | `BB20314E3C5B5FF5ED0FF13BC71AE2CAE56B735702CB5479B3C06E16D7CAEB7D` |
| `product-docs` | `references/greenfield-init.md` | `963141460DF8BC1295AD06F8C3DA23EE2652C853FE2445E29C6D7180AF37FEAC` |
| `product-docs` | `references/intent-plan-lifecycle.md` | `281D87D78CD2BB078B0BC0491D58A2C51B852489331CAB1C5E117764A22F220B` |
| `product-docs` | `references/intent-preservation.md` | `B685B25835A70FE92015CE92B899408C2F32E8EC75A0C86928734AE0D47F5EA1` |
| `product-docs` | `references/quality-specialization-plan.md` | `D92FEAAF6432D72E6ABFA6280B5397ACCE79E75812E0CCE52B76AC7CB3E4C469` |
| `architecture` | `SKILL.md` | `94DA4DBFE28E51281FF12BFBF08251B61CD57DB1AE885C49AC43EFF7DC632F24` |
| `architecture` | `agents/openai.yaml` | `48491B911441C57D99F63FA381B566C8466925692803332A1FB9576289122DAD` |
| `architecture` | `references/verification-and-data.md` | `1363E146A15CE8609DE11DBD7BFC96A49B79D51AD799D77778343B75BED93B9D` |
| `design-standards` | `SKILL.md` | `7D53BC35725DC9ECD9D334CE4A675C06A9356427A3ABA0B6098FDFB8ECA91AB3` |
| `design-standards` | `agents/openai.yaml` | `767CEC489B09D543EEB742369199A7064CDF7CF4DC86953C6BC32A43AF57686C` |
| `design-standards` | `references/visual-verification.md` | `BDD5A627D3401E7C33B8C79A5C1F5C9B618B07C4F358AE02532A96D584B4E32B` |
| `code-quality` | `SKILL.md` | `72C894CF05183B746061DA7AD3DFB0C1F32B5FE72406EE38DEE9A5537172FD74` |
| `code-quality` | `agents/openai.yaml` | `F183C6B92EF503DA5BA481AF366DC8F1C631A1B87E86205CBD8335BBF1A4703A` |
| `code-quality` | `references/review-and-tests.md` | `E77FBE8784AEA4BDDDF034F7A7F900760A465D8ED74F24BFC1EA7B436EDE38AE` |

### Product-docs material to retain

The installed 1.0.12 package has already completed the modernization relevant to this
conversion: Capture/Evidence/Authority/Orchestration/Closure/Editing; Source/Ask/Propagate;
Route/Verify; material-only early clarification; and the simplified Closure/Editing
responsibilities. Preserve these as the starting contract for `babata-requirement`, not
as an invitation to repeat the prior rewrite.

The retained specialization plan says the original four-layer quality chain and three
specialist Skills were initially implemented on 2026-10-11. Its remaining evidence
limitations are still useful: independent real-project behavior for each specialist
has not been established by its recorded manual scenario review, and the design process
still needs evidence from an actual UI/UX task and rendered output. These are future
validation items for the renamed Skills, not unfinished permission to rerun old work.

The current/latest entry of the historical workspace replication plan records the
2026-11-02 `skill-review` distribution as complete; older `current` wording below it is
historical. Preserve it as lineage evidence and extract only unresolved obligations
that remain relevant. Do not promote old gate sequences or completed skill work into
the new contract.

### Mapping outcome and remaining source-map work

- `product-docs` maps to `babata-requirement`; its six-module structure and support
  references stay in scope for detailed content mapping.
- `architecture` maps to `babata-architecture`; retain its verification-and-data
  reference and separate architecture acceptance from code and product acceptance.
- `design-standards` maps to `babata-uiux`; retain visual-verification guidance and
  its exploration → adopted standards → template → actual output review loop.
- `code-quality` maps to `babata-development`; retain review-and-tests guidance and its
  implementation/repair loop, separate from architecture decisions.
- Exact source Git commit ancestry has not been verified from Babata. The installed
  package versions and hashes are captured here; a later conversion may use these
  installed packages as its input snapshot unless the user requests source-commit
  provenance from the other repository.
- Stage `source-map` is complete for local package identity, Babata target collision
  check and residual-plan triage. The content-by-content conversion matrix belongs to
  `mece-contract`; it has not started.

## Babata atomization philosophy

Keep each Skill as a small, independently callable responsibility. Keep executable
atoms narrower still. A useful atom contract states only what the caller needs:

| Contract field | Purpose |
| --- | --- |
| Trigger and goal | When this atom is useful and what it must produce |
| Inputs and scope | Accepted inputs, identity and bounded target |
| Output and side effects | Returned result and any writes or external actions |
| Invariants | Ownership, permissions, data integrity and stable identities |
| Idempotency and recovery | Safe replay, conflict behavior and how to resume or report partial work |
| Verification | Deterministic checks and evidence level; semantic or user decisions remain explicit |

Do not add an atom, protocol, configuration file or orchestration layer merely to make
the architecture look complete. Reuse established tools and repository-native gates.

## Language policy

Treat the user's language preference as a default with evidence based exceptions, not
as a ban on other languages:

| Workload | Default | Use an exception when |
| --- | --- | --- |
| Long lived deterministic core, data integrity, portable CLI and structural checking | Rust | A maintained existing implementation or ecosystem dependency is a better fit |
| Browser automation, browser extension and web interaction | TypeScript | The target's supported interface requires another language |
| One off processing, data science or a high value Python ecosystem | Python | The result becomes a durable core contract; then evaluate a typed production implementation separately |
| Hardware, driver, GPU/native interface, real time or proven performance bottleneck | C/C++ | The capability genuinely requires native access or measurements justify the cost |

Do not choose C/C++ on speculative performance grounds. Do not rewrite an adequate
browser or data science implementation in Rust just for uniformity.

## Rust atoms and distribution

The Babata workspace already has Rust CLI and project gates. Inventory and reuse them
before implementing new checks. The candidate shared executable can expose narrow,
independently callable commands; it is not a new Agent or a single `do everything`
orchestrator.

| Candidate | Priority | Deterministic scope | Explicit limit |
| --- | --- | --- | --- |
| `docs check` | First | Configured document IDs and paths, local links, explicit trace markers, single active marker and corresponding entry | Does not judge intent, requirement quality or evidence sufficiency |
| `architecture check` | Later, after boundaries are adopted | Inspect Rust/Cargo dependency graph against an explicit allowed-edge profile and selected structural contracts | Does not prove a design is fit for the user goal |
| `uiux check` | Conditional | Validate machine-readable design tokens, template structure or objective contrast thresholds when such standards exist | Does not replace actual rendering, interaction review or visual judgment |
| Development gates | Reuse first | Existing `cargo fmt`, Clippy, build/test and repository gate entry points | No new wrapper unless repeated use demonstrates a concrete benefit |

The checker accepts a repository root and optional, versioned manifest; it never embeds
Babata absolute paths or requires `BABATA_*` variables. It is read only, reports stable
rule IDs and file locations, supports text/JSON output, and returns predictable exit
codes. It checks only declared invariants. A failed check identifies a concrete issue;
a pass does not claim semantic correctness or user acceptance.

Build the Rust tool in CI for supported platforms and distribute prebuilt binaries with
version and checksums; Skills must not compile source on invocation. The current Babata
process does not create GitHub Releases by default. Before promising an independently
downloadable binary, choose an authorized distribution route. Until then the Rust atom
is optional: Skills can use repository native checks and must report when the binary
was unavailable. Do not make a non portable binary a hard dependency of a portable Skill.

## UI/UX source map

Read the installed `design-standards 1.1.1` entry (122 lines), UI metadata, and
visual-verification reference (70 lines). All three SHA-256 hashes match the inventory
above. Use the following dispositions for `babata-uiux`.

| Source area | Conversion disposition |
| --- | --- |
| Entry and exploration | Keep the audience, task, medium and adopted standards. Make moodboards conditional on open visual direction. |
| Principles, standards and templates | Keep observable rules, native styles, tokens, required states and template variations. Move medium-specific examples to the visual reference. |
| Inspect and refine | Keep actual renders, affected sizes/pages/states, relevant interaction and accessibility checks, location-specific defects, and re-inspection after repair. Report gaps in evidence when a render or interaction is unavailable. |
| Return and metadata | Keep the artifact and standard versions, inspection scope and evidence, and responsible owner. Use the new skill name in UI metadata and route requirement, architecture and implementation issues by responsibility. |
| Babata examples | Generalize the learning-view example into content completeness, meaningful status and source access. Keep repository-specific thresholds and layouts with their owning project. |

The conversion should cover a targeted UI repair, a document or slide export review,
and a visual review where the actual output is unavailable. The UI/UX owner reviews
observable interaction and rendered output. Product acceptance belongs to requirement,
interfaces and data ownership to architecture, and implementation and tests to development.

## Detailed execution plan

`source-map`, `mece-contract` and the first two conversions are complete. On
2026-12-17, the architecture review was applied in `0.1.1`. The description now targets
system boundaries, Verify is shorter, quality targets are conditional, and a new
abstraction needs an observed reason. The three references and six sections remain.

Both local packages passed format, link and portability checks. The installed
`babata-architecture 0.1.1` (5 files) and `babata-requirement 0.1.1` (7 files) match the
checkout by SHA-256. The original `architecture 1.1.1` and `product-docs 1.0.12` packages
were moved intact to versioned directories under `~/.agents/skills-disabled/`. This round
verified file installation. Live skill discovery, scenario execution and user acceptance
remain open. Repository delivery is tracked in [#255](https://github.com/jadelaglace/babata/issues/255).

The UI/UX source map is the completed next step. The next implementation step is
`uiux-conversion`. Rust work remains planned.

| Stage ID | Work | Repository and owners | Exit evidence |
| --- | --- | --- | --- |
| `source-map` | Snapshot current four installed Skills, versions, files, references, UI metadata and Babata target-directory state; classify remaining product-docs and specialization-plan evidence | Babata repo proposal; maintainer crosswalk | Installed file/hash matrix and Babata target check recorded; old lineage evidence distinguished from work still requiring validation; unknown external Git commit stays explicit |
| `mece-contract` | Confirm names, triggers, owner question, inputs/outputs and exclusions; review pairwise overlaps and gaps | Babata proposal; four Skill owners | Every responsibility has one primary owner; no mandatory four Skill route |
| `requirement-conversion` | Convert product-docs 1.0.12 while preserving its six modules, simplified Authority/Orchestration/Closure/Editing, Ask behavior and useful remaining plan | `02_skills/babata-requirement/` | **Initial package complete:** Skill format, 7-file local-link check and portability check pass; thin 0.1.1 entry verified; scenario review and user acceptance remain open |
| `architecture-source-map` | Read-only map of installed architecture package, references, metadata and Babata architecture overlap | Babata proposal | **Complete:** 126-line entry and 77-line reference mapped into keep/compress/generalize/exclude dispositions; installed identity recorded |
| `architecture-mece` | Reorganize retained content into Scope/Decision/Contract/Quality/Verify/Return | `02_skills/babata-architecture/` | **Complete:** six conceptual modules have unique ownership; no mandatory six-step execution; boundaries with requirement/UI/UX/development retained |
| `architecture-conversion` | Write and review the thin Babata branded entry and progressive references from the approved map | `02_skills/babata-architecture/` | **Local package complete:** `0.1.1` passes format, links and portability, and installed files match by SHA-256. Scenario review and user acceptance remain open. |
| `uiux-source-map` | Map installed design entry, metadata and reference to the conversion scope | UI/UX source map above | **Complete:** all three source hashes verified and conversion dispositions recorded. |
| `uiux-conversion` | Distill design-standards for UI/UX, design principles, standards, templates and actual artifact review | `02_skills/babata-uiux/` | Visual/interaction acceptance is based on actual outputs; no backend architecture duplicated |
| `development-conversion` | Distill code-quality for implementation, code review, tests and repair against adopted contracts | `02_skills/babata-development/` | Code level responsibility is separate from architecture and product/UI acceptance |
| `rust-contract` | Map existing PowerShell and Rust gates to candidate deterministic rules; define manifest, CLI input/output, exit codes and non-goals | Babata architecture proposal before code | One source for each rule; check behavior is clearly distinguishable from semantic judgment |
| `rust-docs-atom` | Implement the first read only docs check and connect it to an existing Babata gate | `01_app/` Rust workspace and `05_scripts/` gate integration | Build and scoped validation evidence; existing boundary gate remains meaningful |
| `rust-boundary-atoms` | Add architecture graph checking only if explicit Rust boundary rules need an executable guard; add UI/UX checks only if stable tokens/contracts justify them | Babata Rust workspace | Separate evidence per rule; no check invented solely to claim coverage |
| `distribution` | Decide and implement prebuilt binary packaging for supported platforms; update Skills to discover the optional binary and fallback honestly | Babata CI/release plus `02_skills/` | Versioned binaries and checksums, or explicit decision that the tool remains repository-local; no runtime compilation |
| `scenario-review` | Run representative requests through each Skill, including cases that should skip specialist routing, ask the user, or report missing evidence | Skills and isolated fixtures | MECE conflicts/gaps recorded; Skill format/link checks and appropriate code validation reported separately |
| `installation` | Install only after source/release approval; compare file inventories and hashes, ensure old names do not create duplicate active routes | Local `.agents/skills/` | Read-back matches approved source; old entry retirement is explicit and recoverable |

## Governance and completion

- First record the approved plan in Babata GitHub Issues; each implementation change uses
  a short `codex/` branch and PR under the current Babata process.
- Keep Skills and Rust implementation in the Babata repository; generic language means
  the installed packages can operate in other repositories, not that their source must
  live in the separate agent-skills repository.
- Do not edit the four current local Skills or alter local installation until the
  corresponding package is approved and verified.
- Do not create a GitHub Release or claim portable binary distribution until the
  distribution route is explicitly selected under Babata release policy.
- Report engineering build/check evidence separately from Agent scenario review and
  user acceptance.

Further release and distribution decisions are recorded as their scope is adopted.

## Research basis

- [Anthropic: Building effective agents](https://www.anthropic.com/engineering/building-effective-agents) — simple composable patterns; add orchestration only when it improves the task.
- [OpenAI Agents SDK: Agents](https://openai.github.io/openai-agents-python/agents/) — manager-as-tool and handoff are distinct routing choices.
- [C4 model](https://c4model.com/introduction) — architecture can be explained at useful levels of zoom rather than drawing every level for every change.
- [NASA: Requirements and System Design](https://www.nasa.gov/wp-content/uploads/2023/12/requirements-and-system-design-2023-nov-29.pdf) — requirements should be clear, verifiable and traceable.
- Existing Babata contracts: `00_docs/00_requirements/00_a_REQUIREMENTS.md`, `00_docs/03_architecture/03_a_ARCHITECTURE.md`, `00_docs/04_process/04_a_DEVELOPMENT_PROCESS.md`, and `02_skills/README.md`.
