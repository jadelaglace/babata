---
name: babata-skill-forge
description: Create, revise or audit an Agent Skill package. Use for SKILL.md and skill metadata, activation and missed or false triggers, progressive loading, context budgets, and converting repeatable skill steps into tested tools.
metadata:
  version: "0.1.0"
---

# Babata Skill Forge

Use the target host's official Skill contract and realistic requests from the
project. Preserve the intended outcome and identify the behavior the skill adds.

- Put the action and its distinguishing situations in the description. Test
  neighboring requests likely to match the same terms. Keep host settings in
  host metadata.
- Keep the core path and constraints used on every run in this entry. Give
  conditional references a clear reason to load. Review whether a cold agent
  can find each reference when it needs it.
- Implement repeatable steps with stable inputs and observable checks as
  tested, independently callable tools. Prefer Rust for durable validation
  and portable executables. Use TypeScript for browser-native work, Python
  when a mature library earns its dependency, or C/C++ for a demonstrated
  native or measured performance need. Automate a step when the contract is
  sufficiently clear to test.
- Leave the Agent concrete decisions that need judgment, with the evidence
  and return conditions it needs. Ask the user when a missing goal, permission,
  or consequential tradeoff cannot be resolved from the supplied context.

Run the prebuilt authoring gate from PATH on the finished package:

```text
babata-skill-forge check <skill-directory> --require-evals --strict-context
```

For executable setup, finding details, or sources for the target host, read
[the gate reference](references/gate.md).

When changing discovery or verifying which references the host reads, use
[the routing evaluation guide](references/routing-evals.md).

Resolve gate findings before declaring the package passed. For discovery or
loading changes, compare fresh host runs with the expected cases. Return the
checks actually run and any scenario evidence still outstanding.
