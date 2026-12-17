mod routing;

use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, Parser, Tag};
use serde::Serialize;
use serde_yaml_ng::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};
use tiktoken_rs::CoreBPE;

const ENTRY: &str = "SKILL.md";

#[derive(Default, Serialize)]
struct Report {
    skill_lines: usize,
    entry_lines: usize,
    description_characters: usize,
    discovery_tokens: usize,
    entry_tokens: usize,
    reference_tokens: BTreeMap<String, usize>,
    #[serde(skip)]
    implicit_invocation: bool,
    planned_case_tokens: BTreeMap<String, usize>,
    observed_case_tokens: BTreeMap<String, usize>,
    routing_cases: usize,
    observations_scored: usize,
    observation_host: Option<String>,
    observation_model: Option<String>,
    findings: Vec<Finding>,
}

#[derive(Serialize)]
struct Finding {
    level: &'static str,
    code: &'static str,
    path: String,
    message: String,
}

impl Report {
    fn issue(
        &mut self,
        level: &'static str,
        code: &'static str,
        path: &str,
        message: impl Into<String>,
    ) {
        self.findings.push(Finding {
            level,
            code,
            path: path.into(),
            message: message.into(),
        });
    }

    fn error(&mut self, code: &'static str, path: &str, message: impl Into<String>) {
        self.issue("error", code, path, message);
    }

    fn warning(&mut self, code: &'static str, path: &str, message: impl Into<String>) {
        self.issue("warning", code, path, message);
    }
}

struct Options {
    package: PathBuf,
    strict_context: bool,
    require_evals: bool,
    json: bool,
    observations: Option<PathBuf>,
}

fn options() -> Result<Option<Options>, String> {
    let mut args = env::args_os().skip(1);
    let command = args.next().ok_or("expected check or verify-routing")?;
    if command == "--help" || command == "-h" {
        println!(
            "babata-skill-forge check <skill-directory> [--require-evals] [--strict-context] [--json]\nbabata-skill-forge verify-routing <skill-directory> <observations.json> [--json]"
        );
        return Ok(None);
    }
    if command == "--version" {
        println!("babata-skill-forge {}", env!("CARGO_PKG_VERSION"));
        return Ok(None);
    }
    let package = args.next().ok_or("missing skill directory")?.into();
    let mut opts = Options {
        package,
        strict_context: false,
        require_evals: false,
        json: false,
        observations: None,
    };
    if command == "verify-routing" {
        opts.observations = Some(args.next().ok_or("missing observations JSON")?.into());
        opts.require_evals = true;
    } else if command != "check" {
        return Err("expected check or verify-routing".into());
    }
    for arg in args {
        match arg.to_str() {
            Some("--require-evals") => opts.require_evals = true,
            Some("--strict-context") => opts.strict_context = true,
            Some("--json") => opts.json = true,
            _ => return Err(format!("unknown argument {}", arg.to_string_lossy())),
        }
    }
    Ok(Some(opts))
}

fn main() -> ExitCode {
    let result = options().and_then(|opts| opts.map(run).transpose());
    match result {
        Ok(Some(code)) => ExitCode::from(code),
        Ok(None) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("babata-skill-forge: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(opts: Options) -> Result<u8, String> {
    let root = opts
        .package
        .canonicalize()
        .map_err(|e| format!("skill directory: {e}"))?;
    if !root.is_dir() {
        return Err("skill path must be a directory".into());
    }
    let tokenizer = tiktoken_rs::o200k_base().map_err(|e| format!("load tokenizer: {e}"))?;
    let mut report = Report {
        implicit_invocation: true,
        ..Report::default()
    };
    check_package(&root, &tokenizer, &mut report);
    routing::check(&root, &opts, &mut report);
    let passed = !report.findings.iter().any(|finding| {
        finding.level == "error" || (opts.strict_context && finding.level == "warning")
    });
    if opts.json {
        let output = serde_json::json!({
            "schema_version": 1,
            "passed": passed,
            "tokenizer": "o200k_base",
            "report": report,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?
        );
    } else {
        println!(
            "{} | description {} characters | discovery {} tokens | body {} lines / {} tokens | routing {} cases / {} observed (o200k_base)",
            if passed { "PASS" } else { "FAIL" },
            report.description_characters,
            report.discovery_tokens,
            report.entry_lines,
            report.entry_tokens,
            report.routing_cases,
            report.observations_scored
        );
        for (path, tokens) in &report.reference_tokens {
            println!("reference {path}: {tokens} tokens");
        }
        for finding in &report.findings {
            println!(
                "{} {} {}: {}",
                finding.level, finding.code, finding.path, finding.message
            );
        }
    }
    Ok(u8::from(!passed))
}

fn check_package(root: &Path, tokenizer: &CoreBPE, report: &mut Report) {
    let Some(entry) = read_package_file(root, Path::new(ENTRY), report) else {
        return;
    };
    let Some((header, body)) = frontmatter(&entry) else {
        report.error(
            "frontmatter.delimiters",
            ENTRY,
            "expected YAML between opening and closing --- lines",
        );
        return;
    };
    match serde_yaml_ng::from_str::<Value>(&header) {
        Ok(fields) if fields.is_mapping() => {
            check_fields(root, &fields, tokenizer, report);
            check_codex(root, fields["name"].as_str(), report);
        }
        Ok(_) => report.error(
            "frontmatter.mapping",
            ENTRY,
            "frontmatter must be a YAML mapping",
        ),
        Err(error) => report.error("frontmatter.yaml", ENTRY, error.to_string()),
    }
    report.skill_lines = entry.lines().count();
    report.entry_lines = body.lines().count();
    report.entry_tokens = count_tokens(tokenizer, &body);
    if body.trim().is_empty() {
        report.error(
            "entry.empty",
            ENTRY,
            "add instructions after the frontmatter",
        );
    }
    if report.skill_lines >= 500 {
        report.warning(
            "context.entry_lines",
            ENTRY,
            "Agent Skills recommends keeping SKILL.md under 500 lines",
        );
    }
    if report.entry_tokens >= 5_000 {
        report.warning(
            "context.entry_tokens",
            ENTRY,
            "Agent Skills recommends keeping the body under 5,000 tokens",
        );
    }
    check_references(root, tokenizer, &body, report);
}

fn count_tokens(tokenizer: &CoreBPE, value: &str) -> usize {
    tokenizer.encode_ordinary(value).len()
}

fn frontmatter(entry: &str) -> Option<(String, String)> {
    let mut lines = entry.trim_start_matches('\u{feff}').lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut yaml = Vec::new();
    for line in lines.by_ref() {
        if line == "---" {
            return Some((yaml.join("\n"), lines.collect::<Vec<_>>().join("\n")));
        }
        yaml.push(line);
    }
    None
}

fn check_fields(root: &Path, fields: &Value, tokenizer: &CoreBPE, report: &mut Report) {
    let name = fields["name"].as_str().unwrap_or_default();
    if !(1..=64).contains(&name.len())
        || name.starts_with('-')
        || name.ends_with('-')
        || name.contains("--")
        || !name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        report.error(
            "name.syntax",
            ENTRY,
            "use 1–64 lowercase ASCII letters, digits or isolated hyphens",
        );
    }
    if root.file_name().and_then(|v| v.to_str()) != Some(name) {
        report.error(
            "name.directory",
            ENTRY,
            "name must match the containing directory",
        );
    }
    let description = fields["description"].as_str().unwrap_or_default().trim();
    report.description_characters = description.chars().count();
    report.discovery_tokens = count_tokens(tokenizer, &format!("{name}\n{description}"));
    if !(1..=1_024).contains(&report.description_characters) {
        report.error(
            "description.length",
            ENTRY,
            "use a nonempty description of at most 1,024 characters",
        );
    }
    if let Some(value) = fields.get("compatibility") {
        if !value
            .as_str()
            .is_some_and(|v| (1..=500).contains(&v.trim().chars().count()))
        {
            report.error(
                "compatibility.length",
                ENTRY,
                "use a nonempty string of at most 500 characters",
            );
        }
    }
    if let Some(value) = fields.get("metadata") {
        if !value
            .as_mapping()
            .is_some_and(|map| map.iter().all(|(k, v)| k.is_string() && v.is_string()))
        {
            report.error(
                "metadata.type",
                ENTRY,
                "use a mapping from strings to strings",
            );
        }
    }
    for key in ["license", "allowed-tools"] {
        if fields.get(key).is_some_and(|value| !value.is_string()) {
            report.error("frontmatter.type", ENTRY, format!("{key} must be a string"));
        }
    }
}

fn check_codex(root: &Path, name: Option<&str>, report: &mut Report) {
    const CODEX: &str = "agents/openai.yaml";
    if !root.join(CODEX).exists() {
        return;
    }
    let Some(source) = read_package_file(root, Path::new(CODEX), report) else {
        return;
    };
    let fields = match serde_yaml_ng::from_str::<Value>(&source) {
        Ok(value) if value.is_mapping() => value,
        Ok(_) => {
            report.error("codex.metadata", CODEX, "expected a YAML mapping");
            return;
        }
        Err(error) => {
            report.error("codex.metadata", CODEX, error.to_string());
            return;
        }
    };
    if let Some(interface) = fields.get("interface") {
        if !interface.is_mapping() {
            report.error("codex.interface", CODEX, "interface must be a mapping");
            return;
        }
        for key in [
            "display_name",
            "short_description",
            "default_prompt",
            "icon_small",
            "icon_large",
            "brand_color",
        ] {
            if interface.get(key).is_some_and(|value| !value.is_string()) {
                report.error("codex.interface", CODEX, format!("{key} must be a string"));
            }
        }
        if let Some(text) = interface["short_description"].as_str() {
            if !(25..=64).contains(&text.chars().count()) {
                report.warning(
                    "codex.short_description",
                    CODEX,
                    "OpenAI recommends 25–64 characters",
                );
            }
        }
        if let (Some(prompt), Some(name)) = (interface["default_prompt"].as_str(), name) {
            let invocation = format!("\u{24}{name}");
            let uses_skill = prompt.match_indices(&invocation).any(|(start, matched)| {
                !prompt[start + matched.len()..]
                    .starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            });
            if !uses_skill {
                report.warning(
                    "codex.default_prompt",
                    CODEX,
                    format!("reference {invocation} in the default prompt"),
                );
            }
        }
        for key in ["icon_small", "icon_large"] {
            if let Some(icon) = interface[key].as_str() {
                if !checked_path(root, Path::new(icon)).is_ok_and(|path| path.is_file()) {
                    report.error(
                        "codex.icon",
                        CODEX,
                        format!("{key} must point to a file inside the package"),
                    );
                }
            }
        }
    }
    if let Some(policy) = fields.get("policy") {
        if !policy.is_mapping()
            || policy
                .get("allow_implicit_invocation")
                .is_some_and(|value| !value.is_bool())
        {
            report.error(
                "codex.policy",
                CODEX,
                "policy must be a mapping and allow_implicit_invocation a boolean",
            );
        }
        report.implicit_invocation = policy
            .get("allow_implicit_invocation")
            .and_then(Value::as_bool)
            .unwrap_or(true);
    }
}

fn checked_path(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if !relative.is_relative()
        || relative.components().any(|part| {
            !matches!(
                part,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        })
    {
        return Err("path must stay inside the skill directory".into());
    }
    let full = root
        .join(relative)
        .canonicalize()
        .map_err(|_| "file or directory does not exist")?;
    if !full.starts_with(root) {
        return Err("path resolves outside the skill directory".into());
    }
    Ok(full)
}

fn read_package_file(root: &Path, relative: &Path, report: &mut Report) -> Option<String> {
    let result = checked_path(root, relative)
        .and_then(|path| fs::read_to_string(path).map_err(|error| error.to_string()));
    match result {
        Ok(data) => Some(data),
        Err(error) => {
            report.error("package.read", &relative.to_string_lossy(), error);
            None
        }
    }
}

fn check_references(root: &Path, tokenizer: &CoreBPE, body: &str, report: &mut Report) {
    let direct = markdown_links(root, ENTRY, body, report);
    let mut pending = direct.clone();
    while let Some(reference) = pending.pop_first() {
        if report.reference_tokens.contains_key(&reference) {
            continue;
        }
        let Some(text) = read_package_file(root, Path::new(&reference), report) else {
            continue;
        };
        report
            .reference_tokens
            .insert(reference.clone(), count_tokens(tokenizer, &text));
        pending.extend(markdown_links(root, &reference, &text, report));
        if !direct.contains(&reference) {
            report.warning(
                "references.depth",
                &reference,
                "link this reference from SKILL.md for one-level discovery",
            );
        }
    }
    let references = root.join("references");
    if references.exists() {
        if checked_path(root, Path::new("references"))
            .as_ref()
            .is_ok_and(|path| path == &references)
        {
            scan_references(root, &references, report);
        } else {
            report.error(
                "references.directory",
                "references",
                "use a regular directory inside the package",
            );
        }
    }
}

fn scan_references(root: &Path, directory: &Path, report: &mut Report) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            report.error("references.read", "references", error.to_string());
            return;
        }
    };
    for item in entries {
        let entry = match item {
            Ok(entry) => entry,
            Err(error) => {
                report.error("references.read", "references", error.to_string());
                continue;
            }
        };
        let path = entry.path();
        let relative = path.strip_prefix(root).unwrap_or(&path);
        let label = relative.to_string_lossy().replace('\\', "/");
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {
                // Do not recursively enumerate links or Windows junctions.
                if checked_path(root, relative)
                    .as_ref()
                    .is_ok_and(|resolved| resolved == &path)
                {
                    scan_references(root, &path, report);
                } else {
                    report.error(
                        "references.directory",
                        &label,
                        "reference directory must be a regular directory inside the package",
                    );
                }
            }
            Ok(kind)
                if kind.is_file()
                    && is_markdown(relative)
                    && !report.reference_tokens.contains_key(&label) =>
            {
                report.error(
                    "references.unreachable",
                    &label,
                    "add a Markdown link from the relevant instructions",
                );
            }
            Ok(kind) if kind.is_symlink() => report.error(
                "references.symlink",
                &label,
                "reference entries must use regular files or directories",
            ),
            Err(error) => report.error("references.read", &label, error.to_string()),
            _ => {}
        }
    }
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn markdown_links(root: &Path, source: &str, text: &str, report: &mut Report) -> BTreeSet<String> {
    let mut documents = BTreeSet::new();
    for event in Parser::new(text) {
        let dest = match event {
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url,
            _ => continue,
        };
        let raw = dest.split(['#', '?']).next().unwrap_or_default();
        if raw.is_empty() {
            continue;
        }
        if let Some((scheme, _)) = raw.split_once(':') {
            if scheme.len() > 1
                && scheme != "file"
                && scheme
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'-' | b'.'))
            {
                continue;
            }
        }
        let Ok(target) = percent_decode_str(raw).decode_utf8() else {
            report.error(
                "links.encoding",
                source,
                format!("invalid UTF-8 path {raw}"),
            );
            continue;
        };
        let Some(relative) = normalize_link(source, &target) else {
            report.error(
                "links.path",
                source,
                format!("path {raw} must stay inside the package"),
            );
            continue;
        };
        if let Err(error) = checked_path(root, &relative) {
            report.error("links.target", source, format!("{raw}: {error}"));
            continue;
        }
        if relative.starts_with("references") && is_markdown(&relative) {
            documents.insert(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    documents
}

fn normalize_link(source: &str, dest: &str) -> Option<PathBuf> {
    if dest.starts_with('/') || dest.contains(['\\', ':']) {
        return None;
    }
    let mut normalized = Path::new(source).parent()?.to_path_buf();
    for part in dest.split('/') {
        match part {
            "" | "." => {}
            ".." if !normalized.pop() => return None,
            ".." => {}
            _ => normalized.push(part),
        }
    }
    Some(normalized)
}
