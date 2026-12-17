use crate::{Options, Report, checked_path};
use serde::{Deserialize, de::DeserializeOwned};
use std::{collections::BTreeSet, fs, path::Path};

const EVALS: &str = "evals/routing.json";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    schema_version: u8,
    cases: Vec<Case>,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Trigger,
    NearMiss,
    Explicit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    kind: Kind,
    prompt: String,
    references: Vec<String>,
    #[serde(default)]
    max_skill_tokens: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observations {
    schema_version: u8,
    host: String,
    model: String,
    cases: Vec<Observation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    id: String,
    activated: bool,
    references: Vec<String>,
}

pub fn check(root: &Path, opts: &Options, report: &mut Report) {
    if !root.join(EVALS).exists() && !opts.require_evals {
        return;
    }
    let Some(suite): Option<Suite> = checked_path(root, Path::new(EVALS))
        .and_then(|path| load_json(&path))
        .map_err(|error| report.error("routing.suite", EVALS, error))
        .ok()
    else {
        return;
    };
    if suite.schema_version != 1 {
        report.error("routing.version", EVALS, "expected schema_version 1");
        return;
    }
    check_cases(root, &suite, report);
    if let Some(path) = opts.observations.as_ref() {
        match load_json::<Observations>(path) {
            Ok(actual) => score(&suite, &actual, report),
            Err(error) => report.error("routing.observations", "observations.json", error),
        }
    }
}

fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn check_cases(root: &Path, suite: &Suite, report: &mut Report) {
    let mut ids = BTreeSet::new();
    let mut prompts = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    let mut covered = BTreeSet::new();
    let invocation = format!(
        "\u{24}{}",
        root.file_name().unwrap_or_default().to_string_lossy()
    );
    report.routing_cases = suite.cases.len();
    for case in &suite.cases {
        if case.id.trim().is_empty() || !ids.insert(&case.id) {
            report.error("routing.id", EVALS, "case IDs must be nonempty and unique");
        }
        let prompt = case.prompt.trim();
        if prompt.is_empty() || !prompts.insert(prompt) {
            report.error(
                "routing.prompt",
                EVALS,
                format!("{} needs a nonempty, unique prompt", case.id),
            );
        }
        kinds.insert(case.kind);
        let explicit = prompt.match_indices(&invocation).any(|(start, matched)| {
            !prompt[start + matched.len()..]
                .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        });
        if explicit != (case.kind == Kind::Explicit) {
            report.error(
                "routing.invocation",
                EVALS,
                format!("{} has a mismatched explicit invocation", case.id),
            );
        }
        if case.kind == Kind::NearMiss && !case.references.is_empty() {
            report.error(
                "routing.near_miss",
                EVALS,
                format!("{} must expect zero references", case.id),
            );
        }
        if case.kind != Kind::NearMiss {
            covered.extend(case.references.iter().cloned());
        }
        measure_case(
            case,
            case.kind != Kind::NearMiss,
            &case.references,
            EVALS,
            report,
        );
    }
    if !kinds.contains(&Kind::NearMiss)
        || !kinds.contains(&Kind::Explicit)
        || (report.implicit_invocation && !kinds.contains(&Kind::Trigger))
    {
        report.error("routing.coverage", EVALS, "add an explicit case, a near miss and a trigger case when implicit invocation is enabled");
    }
    for omitted in report
        .reference_tokens
        .keys()
        .filter(|file| !covered.contains(*file))
        .cloned()
        .collect::<Vec<_>>()
    {
        report.error(
            "routing.uncovered_reference",
            EVALS,
            format!("add a positive case that loads {omitted}"),
        );
    }
}

fn measure_case(
    case: &Case,
    activated: bool,
    references: &[String],
    path: &str,
    report: &mut Report,
) {
    let mut seen = BTreeSet::new();
    let mut tokens = if activated { report.entry_tokens } else { 0 };
    for reference in references {
        if !seen.insert(reference) {
            report.error(
                "routing.duplicate_reference",
                path,
                format!("{} lists {reference} more than once", case.id),
            );
            continue;
        }
        if let Some(count) = report.reference_tokens.get(reference) {
            tokens += count;
        } else {
            report.error(
                "routing.unknown_reference",
                path,
                format!("{} references unknown document {reference}", case.id),
            );
        }
    }
    let target = if path == EVALS {
        &mut report.planned_case_tokens
    } else {
        &mut report.observed_case_tokens
    };
    target.insert(case.id.clone(), tokens);
    if let Some(limit) = case.max_skill_tokens {
        if tokens > limit {
            report.error(
                "routing.context_budget",
                path,
                format!(
                    "{} loads {tokens} skill tokens, above its limit of {limit}",
                    case.id
                ),
            );
        }
    }
}

fn score(suite: &Suite, actual: &Observations, report: &mut Report) {
    let path = "observations.json";
    if actual.schema_version != 1 || actual.host.trim().is_empty() || actual.model.trim().is_empty()
    {
        report.error(
            "routing.observation_identity",
            path,
            "record schema_version 1 and the host and model used",
        );
        return;
    }
    report.observation_host = Some(actual.host.clone());
    report.observation_model = Some(actual.model.clone());
    let mut observed = BTreeSet::new();
    for observation in &actual.cases {
        let Some(case) = suite.cases.iter().find(|case| case.id == observation.id) else {
            report.error(
                "routing.unknown_observation",
                path,
                format!("unexpected case {}", observation.id),
            );
            continue;
        };
        if !observed.insert(&observation.id) {
            report.error(
                "routing.duplicate_observation",
                path,
                format!("duplicate observation for {}", observation.id),
            );
            continue;
        }
        report.observations_scored += 1;
        if observation.activated != (case.kind != Kind::NearMiss) {
            report.error(
                "routing.activation",
                path,
                format!("{} activation differed from expectation", case.id),
            );
        }
        let expected: BTreeSet<_> = case.references.iter().collect();
        let observed_files: BTreeSet<_> = observation.references.iter().collect();
        for missing in expected.difference(&observed_files) {
            report.error(
                "routing.reference_missing",
                path,
                format!("{} did not load {missing}", case.id),
            );
        }
        for extra in observed_files.difference(&expected) {
            report.error(
                "routing.reference_extra",
                path,
                format!("{} unexpectedly loaded {extra}", case.id),
            );
        }
        measure_case(
            case,
            observation.activated,
            &observation.references,
            path,
            report,
        );
    }
    for missed in suite
        .cases
        .iter()
        .filter(|case| !observed.contains(&case.id))
    {
        report.error(
            "routing.observation_missing",
            path,
            format!("no observation for {}", missed.id),
        );
    }
}
