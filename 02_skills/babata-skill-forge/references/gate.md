# The authoring gate

Run the executable on the root of a skill package. Use `--json` for CI or tools.
Exit 0 means the selected checks passed, 1 means violations were found, and 2
means invalid invocation or unavailable setup. The check reads files and
reports findings with stable IDs. Fix these at the source and rerun.

The default check enforces metadata and path rules. `--strict-context` makes the
reported recommendations blocking for that run. `--require-evals` requires a
routing suite. Those two flags are Forge's authoring gate. Other repositories
can use their adopted policy alongside the base check.

Maintainers can build from the bundled source with
`cargo install --locked --path <forge-directory>/scripts`. Put the resulting
binary on PATH or provision it in CI. Run it prebuilt during ordinary skill use.
If it is unavailable, report that the Forge gate could not run. The target
host's official validation can still provide its own evidence.

## Sources used

| Source | Effect on the gate or the review |
| --- | --- |
| [Agent Skills specification](https://agentskills.io/specification) | Required name, directory and description constraints and optional field types. Its guidance to stay under 500 lines and 5,000 body tokens, and link references one level deep, produces warnings that the Forge authoring gate can make blocking. |
| [Agent Skills authoring practices](https://agentskills.io/skill-creation/best-practices) | Base instructions on domain knowledge. Keep conditional detail in references, and turn recurring deterministic work into scripts. Review whether a link says when to read it. |
| [Anthropic's official skill creator](https://github.com/anthropics/skills/tree/main/skills/skill-creator) | Evaluate with realistic prompts and iterate on trigger wording and drawbacks. Include close negatives and review failure patterns in the target host. |
| [OpenAI's official skill creator](https://github.com/openai/skills/tree/main/skills/.system/skill-creator) | Put discovery cues in the description. Keep the body to essentials and make supporting resources discoverable from the entry. Codex UI metadata checks apply when `agents/openai.yaml` exists. |
| [GitHub Copilot Agent Skills](https://docs.github.com/en/copilot/concepts/customizations/agent-skills) and [VS Code Agent Skills](https://code.visualstudio.com/docs/agent-customization/agent-skills) | Confirm portable packages and on-demand loading. Check installation and activation in the intended client because discovery settings vary. |
| [Google Gemini CLI Agent Skills](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/skills.md) | Gemini documents metadata discovery, explicit activation through a host tool, and conditional file reads. Observe activation through the target host's own mechanism. |

Text metrics use the embedded `o200k_base` tokenizer. Discovery counts the name
and description. Activation counts the body. Reference and scenario totals
count the Markdown files read, including the body for activated cases. Actual
host budgets also depend on the model, runtime instructions, and tool output.

Local link checks cover Markdown paths and declared Codex icons, including
package containment. Hosts and rendered exports can check URL availability
and fragment resolution separately. Source checks leave description relevance,
the need for Agent judgment, and actual runtime loading to observed scenarios
and targeted review.
