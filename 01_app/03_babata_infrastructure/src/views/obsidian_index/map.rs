use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use babata_application::ApplicationError;
use babata_domain::Sha256;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use super::super::png::{header_dimensions as png_dimensions, renderer_command, wait_for};

pub(super) const PROFILE: &str = "obsidian-project-index/v2";
pub(super) const MERMAID_VERSION: &str = "11.12.0";
const COLORS: [&str; 6] = [
    "#2563EB", "#0F766E", "#9333EA", "#C2410C", "#BE185D", "#4D7C0F",
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    title: String,
    #[serde(default)]
    intro: String,
    sources: Vec<String>,
    branches: Vec<Branch>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Branch {
    title: String,
    points: Vec<MapPoint>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MapPoint {
    summary: String,
    source: String,
    evidence: Vec<String>,
}

struct ValidatedSources {
    bodies: BTreeMap<String, String>,
    hashes: BTreeMap<String, String>,
}

pub(super) fn inputs(
    plan: &Plan,
    project: &Path,
) -> Result<BTreeMap<String, String>, ApplicationError> {
    if plan.branches.is_empty() || plan.branches.len() > COLORS.len() {
        return Err(invalid("expected 1–6 content branches"));
    }
    label(&plan.title)?;
    if !plan.intro.is_empty() {
        label(&plan.intro)?;
        if plan.intro.contains(['[', ']']) || plan.intro.starts_with(['#', '~', '>']) {
            return Err(invalid("intro must be a plain paragraph"));
        }
    }

    let mut files = project_notes(project)?;
    let sources = source_notes(&plan.sources, &mut files)?;
    if !files.is_empty() {
        return Err(invalid(format!("unmapped notes: {:?}", files.keys())));
    }

    let mut branch_names = BTreeSet::new();
    let mut summaries = BTreeSet::new();
    for branch in &plan.branches {
        label(&branch.title)?;
        if branch.points.is_empty() || !branch_names.insert(&branch.title) {
            return Err(invalid(
                "content branches must have unique titles and summaries",
            ));
        }
        for point in &branch.points {
            validate_point(point, &sources.bodies, &mut summaries)?;
        }
    }
    Ok(sources.hashes)
}

fn project_notes(project: &Path) -> Result<BTreeMap<String, PathBuf>, ApplicationError> {
    let mut files = BTreeMap::new();
    let mut folded_names = BTreeSet::new();
    for entry in fs::read_dir(project).map_err(storage)? {
        let entry = entry.map_err(storage)?;
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| invalid("note name must be UTF-8"))?;
        if name.eq_ignore_ascii_case("index") {
            continue;
        }
        if !entry.file_type().map_err(storage)?.is_file()
            || !folded_names.insert(name.to_lowercase())
            || path.extension().is_some_and(|ext| ext != "md")
        {
            return Err(invalid("project notes require unique regular .md files"));
        }
        files.insert(name.to_owned(), path);
    }
    Ok(files)
}

fn source_notes(
    sources: &[String],
    files: &mut BTreeMap<String, PathBuf>,
) -> Result<ValidatedSources, ApplicationError> {
    let mut source_names = BTreeSet::new();
    let mut source_bodies = BTreeMap::new();
    let mut result = BTreeMap::new();
    for source in sources {
        label(source)?;
        if source.contains(['[', ']', '|', '#', '^', '/', '\\']) || !source_names.insert(source) {
            return Err(invalid("source notes must be safe and unique"));
        }
        let path = files
            .remove(source)
            .ok_or_else(|| invalid(format!("missing or repeated source note: {source}")))?;
        let body = fs::read_to_string(path).map_err(storage)?;
        result.insert(
            source.clone(),
            Sha256::of_bytes(body.as_bytes()).to_string(),
        );
        source_bodies.insert(source.clone(), body);
    }
    Ok(ValidatedSources {
        bodies: source_bodies,
        hashes: result,
    })
}

fn validate_point(
    point: &MapPoint,
    source_bodies: &BTreeMap<String, String>,
    summaries: &mut BTreeSet<String>,
) -> Result<(), ApplicationError> {
    label(&point.summary)?;
    if matches!(
        point.summary.as_str(),
        "时间线"
            | "主题"
            | "能力"
            | "问题"
            | "咨询材料"
            | "优势"
            | "支持"
            | "当前目标"
            | "经验"
            | "技能"
            | "笔记"
    ) || point.summary.chars().count() > 56
        || point
            .summary
            .matches(['，', '；', '。', '！', '？'])
            .count()
            > 1
    {
        return Err(invalid(
            "summary nodes must be one concise clause of at most 56 characters",
        ));
    }
    label(&point.source)?;
    let body = source_bodies.get(&point.source).ok_or_else(|| {
        invalid(format!(
            "summary references unknown source: {}",
            point.source
        ))
    })?;
    let evidence_valid = !point.evidence.is_empty()
        && point.evidence.iter().all(|evidence| {
            label(evidence).is_ok() && evidence.chars().count() >= 4 && body.contains(evidence)
        });
    if !evidence_valid || !summaries.insert(point.summary.clone()) {
        return Err(invalid(format!(
            "repeated summary or missing exact evidence in {}",
            point.source
        )));
    }
    Ok(())
}

fn label(value: &str) -> Result<(), ApplicationError> {
    if value.is_empty()
        || value.trim() != value
        || value.chars().any(char::is_control)
        || value.contains(['`', '<', '>', '&', '"'])
    {
        return Err(invalid("map labels must be plain single-line text"));
    }
    Ok(())
}

pub(super) fn source(plan: &Plan) -> String {
    let mut graph = concat!(
        "%%{init: {\"flowchart\": {\"useMaxWidth\": true, \"htmlLabels\": true, ",
        "\"curve\": \"basis\", \"nodeSpacing\": 12, \"rankSpacing\": 24, \"wrappingWidth\": 300}, ",
        "\"themeVariables\": {\"fontFamily\": \"Inter, Segoe UI, Microsoft YaHei, sans-serif\", ",
        "\"fontSize\": \"20px\"}}}%%\n",
        "flowchart LR\n",
        "  classDef text fill:transparent,stroke:transparent,color:#1E293B,font-size:20px\n",
        "  classDef heading fill:transparent,stroke:transparent,color:#0F172A,font-size:22px,font-weight:700\n",
        "  classDef internal-link fill:transparent,stroke:transparent,color:#0F172A,font-size:20px,font-weight:600\n",
    ).to_owned();
    let _ = writeln!(graph, "  root[\"{}\"]:::heading", plan.title);
    let mut edge = 0;
    for (index, branch) in plan.branches.iter().enumerate() {
        let id = format!("theme{index}");
        let color = COLORS[index];
        let start = edge;
        let _ = writeln!(graph, "  root --- {id}[\"{}\"]:::heading", branch.title);
        edge += 1;
        for (point_index, point) in branch.points.iter().enumerate() {
            let node = format!("{id}point{point_index}");
            let _ = writeln!(graph, "  {id} --- {node}[\"{}\"]:::text", point.summary);
            edge += 1;
        }
        let edges = (start..edge)
            .map(|edge| edge.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(graph, "  linkStyle {edges} stroke:{color},stroke-width:2px");
    }
    let source_start = edge;
    let _ = writeln!(graph, "  root --- sourceNotes[\"阅读原文\"]:::heading");
    edge += 1;
    for (index, note) in plan.sources.iter().enumerate() {
        let _ = writeln!(
            graph,
            "  sourceNotes --- source{index}[\"{note}\"]:::internal-link"
        );
        edge += 1;
    }
    let edges = (source_start..edge)
        .map(|edge| edge.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let _ = writeln!(
        graph,
        "  linkStyle {edges} stroke:#64748B,stroke-width:1.75px"
    );
    graph
}

pub(super) fn index(plan: &Plan, mermaid: &str) -> Vec<u8> {
    let mut index = format!("# {}\n\n", plan.title);
    if !plan.intro.trim().is_empty() {
        let _ = writeln!(index, "{}\n", plan.intro.trim());
    }
    let _ = writeln!(
        index,
        "## 项目脑图\n\n```mermaid\n{mermaid}```\n\n> [!info]- 位图版本（打印 / 离线 / 渲染回退）\n> ![[media/project-index-map.png|760]]\n\n## 阅读原文"
    );
    for note in &plan.sources {
        let _ = writeln!(index, "- [[{note}]]");
    }
    index.into_bytes()
}

pub(super) fn render(
    workspace: &Path,
    cli: &Path,
    mermaid: &str,
    notes: &BTreeMap<String, String>,
) -> Result<Vec<u8>, ApplicationError> {
    let cli = cli.canonicalize().map_err(storage)?;
    let package_file = cli
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| invalid("expected Mermaid CLI src/cli.js"))?
        .join("package.json");
    let package: serde_json::Value =
        serde_json::from_slice(&fs::read(package_file).map_err(storage)?).map_err(invalid)?;
    if package["name"] != "@mermaid-js/mermaid-cli"
        || package["version"] != MERMAID_VERSION
        || cli.file_name().is_none_or(|name| name != "cli.js")
    {
        return Err(invalid(format!(
            "expected Mermaid CLI {MERMAID_VERSION} src/cli.js"
        )));
    }

    fs::write(workspace.join("map.mmd"), mermaid).map_err(storage)?;
    for output in ["map.svg", "map.png"] {
        let mut child = renderer_command()
            .current_dir(workspace)
            .arg(&cli)
            .args([
                "-i", "map.mmd", "-o", output, "-b", "white", "-w", "2200", "-H", "1600",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(storage)?;
        if !wait_for(&mut child, Duration::from_secs(45))?.success() {
            return Err(invalid(format!("Mermaid CLI failed to render {output}")));
        }
        if output == "map.svg" {
            verify_svg(
                &fs::read_to_string(workspace.join(output)).map_err(storage)?,
                notes,
            )?;
        }
    }
    let png = fs::read(workspace.join("map.png")).map_err(storage)?;
    verify_png(&png)?;
    Ok(png)
}

fn verify_svg(svg: &str, notes: &BTreeMap<String, String>) -> Result<(), ApplicationError> {
    let document = Html::parse_fragment(svg);
    let selector = |query| Selector::parse(query).expect("constant CSS selector");
    let roots = selector("svg");
    let root = document
        .select(&roots)
        .next()
        .ok_or_else(|| invalid("missing SVG root"))?;
    let view_box = root
        .attr("viewBox")
        .unwrap_or_default()
        .split_ascii_whitespace()
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(invalid)?;
    let max_width = root
        .attr("style")
        .unwrap_or_default()
        .split(';')
        .filter_map(|rule| rule.trim().strip_prefix("max-width:"))
        .find_map(|value| value.trim().strip_suffix("px")?.parse::<f64>().ok());
    if root.attr("width") != Some("100%")
        || view_box.len() != 4
        || view_box.iter().any(|value| !value.is_finite())
        || view_box[2] <= 0.0
        || view_box[3] <= 0.0
        || !max_width.is_some_and(|width| width.is_finite() && width > 0.0)
    {
        return Err(invalid("Mermaid SVG is not responsive"));
    }
    let links = selector("svg g.internal-link > g.label > foreignObject > div");
    let mut actual = document
        .select(&links)
        .map(|label| label.text().collect::<String>())
        .collect::<Vec<_>>();
    actual.sort();
    if !actual.iter().eq(notes.keys()) {
        return Err(invalid(
            "Mermaid SVG internal-link labels differ from project notes",
        ));
    }
    Ok(())
}

pub(super) fn verify_png(bytes: &[u8]) -> Result<(u32, u32), ApplicationError> {
    let (width, height) = png_dimensions(bytes)?;
    if 20 * 760 < u64::from(width) * 11 || u64::from(height) * 100 > u64::from(width) * 140 {
        return Err(invalid(format!(
            "PNG exceeds readability limits at 760px ({width}×{height})"
        )));
    }
    Ok((width, height))
}

pub(super) fn invalid(error: impl std::fmt::Display) -> ApplicationError {
    ApplicationError::Integrity(format!("Obsidian index: {error}"))
}

pub(super) fn storage(error: impl std::fmt::Display) -> ApplicationError {
    ApplicationError::Storage(format!("Obsidian index: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_requires_responsive_root_and_exact_links() {
        let notes = BTreeMap::from([("付费 咨询".to_owned(), "hash".to_owned())]);
        let svg = r#"<svg width="100%" viewBox="0 0 320 180" style="max-width:320px;">
<g class="node internal-link"><g class="label"><foreignObject><div>付费 咨询</div></foreignObject></g></g>
</svg>"#;
        assert!(verify_svg(svg, &notes).is_ok());
        assert!(verify_svg(&svg.replace("100%", "320"), &notes).is_err());
        assert!(verify_svg(&svg.replace("internal-link", "not-a-link"), &notes).is_err());
        assert!(verify_svg(&svg.replace("付费 咨询", "咨询"), &notes).is_err());
    }

    #[test]
    fn plan_requires_complete_sources_and_grounded_content_summaries() {
        let project = tempfile::tempdir().unwrap();
        fs::write(
            project.path().join("Alpha.md"),
            "This grounded detail comes from the source.",
        )
        .unwrap();
        fs::write(
            project.path().join("Beta.md"),
            "This supporting note comes from the source.",
        )
        .unwrap();
        let mut plan: Plan = serde_json::from_str(
            r#"{
            "title":"Project", "sources":["Alpha","Beta"], "branches":[
                {"title":"This caused the next event", "points":[
                    {"summary":"This detail is grounded.", "source":"Alpha", "evidence":["grounded detail"]},
                    {"summary":"This support is grounded.", "source":"Beta", "evidence":["supporting note"]}
                ]}
            ]
        }"#,
        )
        .unwrap();
        let result = inputs(&plan, project.path()).unwrap();
        let graph = source(&plan);
        assert_eq!(result.len(), 2);
        assert!(graph.contains("flowchart LR"));
        assert!(graph.contains(":::internal-link"));
        assert!(graph.contains("This detail is grounded."));
        assert!(graph.contains("阅读原文"));
        assert!(index(&plan, &graph).ends_with(b"- [[Beta]]\n"));
        plan.branches[0].points[0].evidence = vec!["Unsupported".to_owned()];
        assert!(inputs(&plan, project.path()).is_err());
        plan.branches[0].points[0].evidence = vec!["grounded detail".to_owned()];
        plan.branches[0].points[0].summary = "时间线".to_owned();
        assert!(inputs(&plan, project.path()).is_err());
        plan.branches[0].points[0].summary = "This detail is grounded.".to_owned();
        plan.branches[0].points[0].source = "Missing".to_owned();
        assert!(inputs(&plan, project.path()).is_err());
    }
}
