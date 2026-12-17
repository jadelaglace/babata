# Evaluate skill routing

Use [Agent Skills description optimization](https://agentskills.io/skill-creation/optimizing-descriptions)
and [skill evaluation](https://agentskills.io/skill-creation/evaluating-skills)
when choosing cases and interpreting differences between runs.

Write `evals/routing.json` with `schema_version` 1 and a `cases` array. Each
case has a unique `id`, a realistic `prompt`, a `kind`, and the exact Markdown
`references` expected to be read. Set `max_skill_tokens` when the use case
has an explicit context budget.

- `trigger` describes a real task without naming the skill. Include an ordinary
  request that clearly benefits from it and a less obvious one.
- `near_miss` sounds similar but uses another workflow. Expect zero references.
- `explicit` names the skill with the host's `$skill-name` syntax.
- Include an activated case for every linked reference. Select the reference
  set for the prompt at hand. Use additional and held-out cases when tuning an
  ambiguous description or making a stronger claim about routing quality.

Start a fresh run for each prompt with the target host's ordinary discovery
settings and relevant neighboring skills. Apply the same settings to baseline
and revised runs. The evaluator records the host and model, observed activation,
and only references actually read. Keep the underlying traces as evidence.

For each case, record `id`, `activated` and `references` under `cases` in a JSON
object with `schema_version` 1, `host` and `model`. Pass those observations to:

```text
babata-skill-forge verify-routing <skill-directory> <observations.json> --json
```

Fix false activations and missed activations in the description or discovery
settings. Fix missing or extra reference reads at the instruction that routes
to them. Score fresh observations after changes. The checker compares the
recorded observations with expected activation, references and any scenario
token ceiling. A static pass with zero observed cases leaves host behavior
unverified.
