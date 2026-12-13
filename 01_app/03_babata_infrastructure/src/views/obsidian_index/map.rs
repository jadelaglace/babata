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

pub(super) const PROFILE: &str = "obsidian-project-index/v4";
pub(super) const PREVIOUS_PROFILES: [&str; 2] =
    ["obsidian-project-index/v2", "obsidian-project-index/v3"];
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
    #[serde(default)]
    navigation: Vec<Navigation>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Navigation {
    title: String,
    note: String,
    #[serde(default)]
    group: String,
    #[serde(default)]
    heading: String,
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
    validate_navigation(&plan.navigation, &sources.bodies)?;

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

fn validate_navigation(
    navigation: &[Navigation],
    bodies: &BTreeMap<String, String>,
) -> Result<(), ApplicationError> {
    for entry in navigation {
        label(&entry.title)?;
        if !entry.group.is_empty() {
            label(&entry.group)?;
        }
        let body = bodies
            .get(&entry.note)
            .ok_or_else(|| invalid("navigation references an unknown note"))?;
        if !entry.heading.is_empty() {
            label(&entry.heading)?;
            let matches = body
                .lines()
                .filter(|line| {
                    let text = line.trim_start_matches('#');
                    text.len() != line.len() && text.trim() == entry.heading
                })
                .count();
            if matches != 1 {
                return Err(invalid("navigation heading must exist exactly once"));
            }
        }
    }
    Ok(())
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
        "%%{init: {\"theme\": \"base\", \"flowchart\": {\"useMaxWidth\": true, \"htmlLabels\": true, ",
        "\"curve\": \"basis\", \"nodeSpacing\": 16, \"rankSpacing\": 34, \"padding\": 6, \"wrappingWidth\": 420}, ",
        "\"themeVariables\": {\"fontFamily\": \"Microsoft YaHei, Segoe UI, sans-serif\", ",
        "\"fontSize\": \"20px\"}}}%%\n",
        "flowchart LR\n",
        "  classDef text fill:transparent,stroke:transparent,color:#1E293B,font-size:20px,font-family:Microsoft YaHei,text-align:left\n",
        "  classDef heading fill:transparent,stroke:transparent,color:#0F172A,font-size:22px,font-family:Microsoft YaHei,font-weight:700,text-align:left\n",
    ).to_owned();
    let _ = writeln!(graph, "  root[\"{}\"]:::heading", plan.title);
    let mut edge = 0;
    for (index, branch) in plan.branches.iter().enumerate() {
        let id = format!("theme{index}");
        let color = COLORS[index];
        let start = edge;
        let _ = writeln!(graph, "  root --- {id}[\"{}\"]:::heading", branch.title);
        edge += 1;
        let _ = writeln!(graph, "  {id} --- {id}J(( ))");
        let _ = writeln!(
            graph,
            "  style {id}J fill:#FFFFFF,stroke:{color},stroke-width:2px,padding:2px"
        );
        edge += 1;
        for (point_index, point) in branch.points.iter().enumerate() {
            let node = format!("{id}point{point_index}");
            let _ = writeln!(graph, "  {id}J --- {node}[\"{}\"]:::text", point.summary);
            edge += 1;
        }
        let edges = (start..edge)
            .map(|edge| edge.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(graph, "  linkStyle {edges} stroke:{color},stroke-width:2px");
    }
    graph
}

pub(super) fn index(plan: &Plan, mermaid: &str) -> Vec<u8> {
    let title = serde_json::to_string(&plan.title).expect("title serializes");
    let mut index = format!(
        "---\nbabata_type: c2_project_index\nvariant: c2\nstatus: pending_user_acceptance\ntemplate_profile: {PROFILE}\ntitle: {title}\n---\n\n# {}\n\n",
        plan.title
    );
    if !plan.intro.trim().is_empty() {
        let _ = writeln!(index, "{}\n", plan.intro.trim());
    }
    let _ = writeln!(
        index,
        "## 项目脑图\n\n```mermaid\n{mermaid}```\n\n> [!info]- 位图版本（打印 / 离线 / 渲染回退）\n> ![[media/project-index-map.png|760]]\n\n## 阅读原文\n"
    );
    if plan.navigation.is_empty() {
        for note in &plan.sources {
            let _ = writeln!(index, "- [[{note}]]");
        }
    } else {
        let mut group = "";
        for entry in &plan.navigation {
            if entry.group != group {
                group = &entry.group;
                if !group.is_empty() {
                    let _ = writeln!(index, "\n### {group}\n");
                }
            }
            let target = if entry.heading.is_empty() {
                entry.note.clone()
            } else {
                format!("{}#{}", entry.note, entry.heading)
            };
            let _ = writeln!(index, "- [[{target}|{}]]", entry.title);
        }
    }
    index.into_bytes()
}

pub(super) fn render(
    workspace: &Path,
    cli: &Path,
    mermaid: &str,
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
            verify_svg(&fs::read_to_string(workspace.join(output)).map_err(storage)?)?;
        }
    }
    let png = fs::read(workspace.join("map.png")).map_err(storage)?;
    verify_png(&png)?;
    Ok(png)
}

fn verify_svg(svg: &str) -> Result<(), ApplicationError> {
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
    let navigation = selector("svg .internal-link, svg a");
    if document.select(&navigation).next().is_some() {
        return Err(invalid("Mermaid SVG must only contain content nodes"));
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
    fn svg_requires_responsive_root_and_excludes_navigation() {
        let svg = r#"<svg width="100%" viewBox="0 0 320 180" style="max-width:320px;">
<g class="node"><g class="label"><foreignObject><div>Summary</div></foreignObject></g></g>
</svg>"#;
        assert!(verify_svg(svg).is_ok());
        assert!(verify_svg(&svg.replace("100%", "320")).is_err());
        assert!(
            verify_svg(&svg.replace("class=\"node\"", "class=\"node internal-link\"")).is_err()
        );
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
        assert!(graph.contains("This detail is grounded."));
        assert!(!graph.contains("阅读原文"));
        assert!(!graph.contains("Alpha"));
        assert!(!graph.contains("Beta"));
        assert!(index(&plan, &graph).ends_with(b"- [[Beta]]\n"));
        // Legacy plans have no navigation; source links must still be available.
        assert!(plan.navigation.is_empty());
        plan.navigation.push(Navigation {
            title: "Source detail".to_owned(),
            note: "Alpha".to_owned(),
            group: "Reading".to_owned(),
            heading: "Missing heading".to_owned(),
        });
        assert!(inputs(&plan, project.path()).is_err());
        fs::write(
            project.path().join("Alpha.md"),
            "# Detail\nThis grounded detail comes from the source.",
        )
        .unwrap();
        plan.navigation[0].heading = "Detail".to_owned();
        assert!(inputs(&plan, project.path()).is_ok());
        let page = String::from_utf8(index(&plan, &graph)).unwrap();
        assert!(page.starts_with("---\nbabata_type: c2_project_index\n"));
        assert!(page.contains("### Reading\n\n- [[Alpha#Detail|Source detail]]"));
        assert!(page.contains("> [!info]-"));
        plan.navigation[0].heading = "Invented".to_owned();
        assert!(inputs(&plan, project.path()).is_err());
        plan.navigation.clear();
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
