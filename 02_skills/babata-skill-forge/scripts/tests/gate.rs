use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};
use tempfile::TempDir;

fn create_skill(body: &str) -> (TempDir, std::path::PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let skill = temp.path().join("sample");
    fs::create_dir_all(skill.join("references")).unwrap();
    fs::write(
        skill.join("SKILL.md"),
        format!("---\nname: sample\ndescription: Audit exported tables.\n---\n\n{body}\n"),
    )
    .unwrap();
    (temp, skill)
}

fn run(skill: &Path, command: &str, flags: &[&str]) -> (bool, Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_babata-skill-forge"))
        .arg(command)
        .arg(skill)
        .args(flags)
        .arg("--json")
        .output()
        .unwrap();
    let report = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!("{error}: {}", String::from_utf8_lossy(&output.stderr));
    });
    (output.status.success(), report)
}

fn has(report: &Value, code: &str) -> bool {
    report["report"]["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|finding| finding["code"] == code)
}

#[test]
fn package_accepts_reference_syntax_and_ignores_fenced_links() {
    let (_temp, skill) = create_skill(
        "Read [the guide][guide] before reviewing exports.\n\n[guide]: references/read%20me.md\n\n```md\n[fake](missing.md)\n```",
    );
    fs::write(
        skill.join("references/read me.md"),
        "Look for empty columns.",
    )
    .unwrap();
    let (status, report) = run(&skill, "check", &["--strict-context"]);
    assert!(status, "{report:#}");
    assert!(
        report["report"]["reference_tokens"]["references/read me.md"]
            .as_u64()
            .unwrap()
            > 0
    );
    assert_eq!(report["report"]["observations_scored"], 0);
}

#[test]
fn invalid_metadata_and_missing_targets_fail() {
    let (_temp, skill) = create_skill("");
    fs::write(
        skill.join("SKILL.md"),
        "---\nname: Sample\nmetadata:\n  version: 1\n---\n\n[missing](references/missing.md)\n[outside](%2E%2E/wrong.md)\n",
    )
    .unwrap();
    let (status, report) = run(&skill, "check", &[]);
    assert!(!status);
    for code in [
        "name.syntax",
        "name.directory",
        "description.length",
        "metadata.type",
        "links.target",
        "links.path",
    ] {
        assert!(has(&report, code), "{code} {report:#}");
    }
}

#[test]
fn malformed_vendor_metadata_fails() {
    let (_temp, skill) = create_skill("Check the headers.");
    fs::create_dir(skill.join("agents")).unwrap();
    fs::write(
        skill.join("agents/openai.yaml"),
        "policy:\n  allow_implicit_invocation: no\n",
    )
    .unwrap();
    let (status, report) = run(&skill, "check", &[]);
    assert!(!status);
    assert!(has(&report, "codex.policy"));
}

#[test]
fn nested_reference_and_body_limit_are_enforced_in_strict_mode() {
    let (_temp, skill) = create_skill(&format!(
        "Read [the guide](references/guide.md).\n{}",
        "reasoning ".repeat(5001)
    ));
    fs::write(
        skill.join("references/guide.md"),
        "Open [more details](details.md).",
    )
    .unwrap();
    fs::write(skill.join("references/details.md"), "Detail.").unwrap();
    let (status, report) = run(&skill, "check", &[]);
    assert!(status);
    for code in ["references.depth", "context.entry_tokens"] {
        assert!(has(&report, code), "{report:#}");
    }
    assert!(!run(&skill, "check", &["--strict-context"]).0);
}

#[test]
fn unlinked_markdown_and_missing_suite_are_errors() {
    let (_temp, skill) = create_skill("Inspect each required column.");
    fs::write(skill.join("references/orphan.md"), "Orphaned notes.").unwrap();
    let (status, report) = run(&skill, "check", &["--require-evals"]);
    assert!(!status);
    assert!(has(&report, "references.unreachable"));
    assert!(has(&report, "routing.suite"));
}

fn routing_skill(max_skill_tokens: usize) -> (TempDir, std::path::PathBuf) {
    let (temp, skill) = create_skill("Read [the guide](references/guide.md).");
    fs::write(skill.join("references/guide.md"), "An example.").unwrap();
    fs::create_dir(skill.join("evals")).unwrap();
    let suite = json!({
        "schema_version":1, "cases":[
            {"id":"wanted","kind":"trigger","prompt":"Review the column types before shipping this export.","references":["references/guide.md"],"max_skill_tokens":max_skill_tokens},
            {"id":"near","kind":"near_miss","prompt":"Export this table to a CSV.","references":[]},
            {"id":"named","kind":"explicit","prompt":"Use $sample for this review.","references":[]}
        ]
    });
    fs::write(skill.join("evals/routing.json"), suite.to_string()).unwrap();
    (temp, skill)
}

#[test]
fn routing_scores_only_supplied_observations_and_finds_mismatches() {
    let (temp, skill) = routing_skill(200);
    let result = temp.path().join("observations.json");
    let mut actual = json!({"schema_version":1,"host":"fixture","model":"fixture","cases":[
        {"id":"wanted","activated":true,"references":["references/guide.md"]},
        {"id":"near","activated":false,"references":[]},
        {"id":"named","activated":true,"references":[]}
    ]});
    fs::write(&result, actual.to_string()).unwrap();
    let (status, report) = run(&skill, "verify-routing", &[result.to_str().unwrap()]);
    assert!(status, "{report:#}");
    assert_eq!(report["report"]["observations_scored"], 3);
    actual["cases"][0]["references"] = json!([]);
    actual["cases"][1]["activated"] = json!(true);
    actual["cases"][1]["references"] = json!(["references/guide.md"]);
    actual["cases"].as_array_mut().unwrap().pop();
    fs::write(&result, actual.to_string()).unwrap();
    let (status, report) = run(&skill, "verify-routing", &[result.to_str().unwrap()]);
    assert!(!status);
    for code in [
        "routing.reference_missing",
        "routing.reference_extra",
        "routing.activation",
        "routing.observation_missing",
    ] {
        assert!(has(&report, code), "{code} {report:#}");
    }
}

#[test]
fn context_budget_counts_body_and_reference() {
    let (_temp, skill) = routing_skill(1);
    let (status, report) = run(&skill, "check", &["--require-evals"]);
    assert!(!status);
    assert!(has(&report, "routing.context_budget"));
}
