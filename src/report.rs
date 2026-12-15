//! Rendering: the terminal report, the JSON, and the SVG badge.

use crate::audit::{Audit, Finding};

const BAR: usize = 20;

pub fn text(report: &Audit) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{}  {} public repo{}, {} graded, {} fork{}, {} archived\n\n",
        report.user,
        report.total,
        if report.total == 1 { "" } else { "s" },
        report.original,
        report.forks,
        if report.forks == 1 { "" } else { "s" },
        report.archived
    ));
    out.push_str(&format!(
        "  {:>3} / 100   {}\n\n",
        report.score,
        report.grade()
    ));

    for part in &report.parts {
        let filled = (part.share() * BAR as f64).round() as usize;
        out.push_str(&format!(
            "  {:<12}{:>2}/{:<2}  {}{}  {}/{}\n",
            part.name,
            part.earned(),
            part.weight,
            "█".repeat(filled),
            "░".repeat(BAR - filled),
            part.passed,
            part.total
        ));
    }

    if !report.languages.is_empty() {
        let top: Vec<String> = report
            .languages
            .iter()
            .take(4)
            .map(|(name, count)| format!("{name} {count}"))
            .collect();
        out.push_str(&format!("\n  languages: {}\n", top.join(", ")));
    }

    let with_points: Vec<&Finding> = report
        .findings
        .iter()
        .filter(|finding| finding.points > 0)
        .collect();

    if !with_points.is_empty() {
        out.push_str("\nfix these first\n");
        for (index, finding) in with_points.iter().enumerate() {
            out.push_str(&format!(
                "  {}. {}   +{} pts\n",
                index + 1,
                finding.headline(),
                finding.points
            ));
            out.push_str(&format!("     {}\n", names(&finding.repos)));
            out.push_str(&format!("     {}\n", finding.advice));
        }
    }

    let notes: Vec<&Finding> = report
        .findings
        .iter()
        .filter(|finding| finding.points == 0)
        .collect();
    if !notes.is_empty() {
        out.push_str("\nworth a look\n");
        for finding in notes {
            out.push_str(&format!("  - {}\n", finding.headline()));
            out.push_str(&format!("    {}\n", names(&finding.repos)));
        }
    }

    if with_points.is_empty() {
        out.push_str("\nnothing to fix. this profile reads like a portfolio.\n");
    }
    out
}

/// Show a few names and count the rest, so one bad profile cannot flood the terminal.
fn names(repos: &[String]) -> String {
    const SHOWN: usize = 4;
    if repos.len() <= SHOWN {
        return repos.join(", ");
    }
    format!(
        "{}, +{} more",
        repos[..SHOWN].join(", "),
        repos.len() - SHOWN
    )
}

pub fn json(report: &Audit) -> String {
    let parts: Vec<String> = report
        .parts
        .iter()
        .map(|part| {
            format!(
                "{{\"name\":\"{}\",\"earned\":{},\"weight\":{},\"passed\":{},\"total\":{}}}",
                part.name,
                part.earned(),
                part.weight,
                part.passed,
                part.total
            )
        })
        .collect();

    let findings: Vec<String> = report
        .findings
        .iter()
        .map(|finding| {
            let repos: Vec<String> = finding
                .repos
                .iter()
                .map(|name| format!("\"{}\"", escape(name)))
                .collect();
            format!(
                "{{\"title\":\"{}\",\"severity\":\"{}\",\"points\":{},\"advice\":\"{}\",\"repos\":[{}]}}",
                escape(finding.plural),
                finding.severity.label(),
                finding.points,
                escape(finding.advice),
                repos.join(",")
            )
        })
        .collect();

    let languages: Vec<String> = report
        .languages
        .iter()
        .map(|(name, count)| format!("\"{}\":{count}", escape(name)))
        .collect();

    format!(
        "{{\"user\":\"{}\",\"score\":{},\"grade\":\"{}\",\"total\":{},\"original\":{},\"forks\":{},\"archived\":{},\"parts\":[{}],\"findings\":[{}],\"languages\":{{{}}}}}",
        escape(&report.user),
        report.score,
        report.grade(),
        report.total,
        report.original,
        report.forks,
        report.archived,
        parts.join(","),
        findings.join(","),
        languages.join(",")
    )
}

/// A shields-style badge, sized for a profile README.
pub fn badge(report: &Audit) -> String {
    let label = "repoaudit";
    let value = format!("{}/100", report.score);
    let label_width = 76;
    let value_width = 12 + value.len() as i32 * 7;
    let total = label_width + value_width;

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{total}" height="20" role="img" aria-label="{label}: {value}">
  <title>{label}: {value}</title>
  <linearGradient id="s" x2="0" y2="100%">
    <stop offset="0" stop-color="#bbb" stop-opacity=".1"/>
    <stop offset="1" stop-opacity=".1"/>
  </linearGradient>
  <clipPath id="r"><rect width="{total}" height="20" rx="3" fill="#fff"/></clipPath>
  <g clip-path="url(#r)">
    <rect width="{label_width}" height="20" fill="#555"/>
    <rect x="{label_width}" width="{value_width}" height="20" fill="{color}"/>
    <rect width="{total}" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" font-size="11">
    <text x="{label_center}" y="14">{label}</text>
    <text x="{value_center}" y="14">{value}</text>
  </g>
</svg>
"##,
        total = total,
        label = label,
        value = value,
        label_width = label_width,
        value_width = value_width,
        color = report.color(),
        label_center = label_width / 2,
        value_center = label_width + value_width / 2,
    )
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            control if (control as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", control as u32));
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::audit;
    use crate::github::Repo;

    fn sample() -> Audit {
        let repos = vec![
            Repo {
                name: "good".to_string(),
                description: Some("A project that is actually finished".to_string()),
                fork: false,
                archived: false,
                size_kb: 20,
                language: Some("Rust".to_string()),
                topics: vec!["rust".to_string()],
                license: Some("MIT".to_string()),
                pushed_at: Some("2026-12-01T00:00:00Z".to_string()),
                homepage: None,
                stars: 0,
            },
            Repo {
                name: "ghost".to_string(),
                description: None,
                fork: false,
                archived: false,
                size_kb: 0,
                language: None,
                topics: Vec::new(),
                license: None,
                pushed_at: Some("2026-12-01T00:00:00Z".to_string()),
                homepage: None,
                stars: 0,
            },
        ];
        audit("someone", repos, 20_771)
    }

    #[test]
    fn text_report_has_a_score_and_fixes() {
        let report = text(&sample());
        assert!(report.contains("someone  2 public repos"));
        assert!(report.contains("/ 100"));
        assert!(report.contains("fix these first"));
        assert!(report.contains("ghost"));
    }

    #[test]
    fn bars_are_always_twenty_cells() {
        let report = text(&sample());
        for line in report.lines() {
            if line.contains('█') || line.contains('░') {
                let cells = line.chars().filter(|c| *c == '█' || *c == '░').count();
                assert_eq!(cells, BAR, "line: {line}");
            }
        }
    }

    #[test]
    fn long_lists_are_truncated() {
        let repos: Vec<String> = (0..9).map(|index| format!("repo{index}")).collect();
        assert_eq!(names(&repos), "repo0, repo1, repo2, repo3, +5 more");
        assert_eq!(names(&repos[..2]), "repo0, repo1");
    }

    #[test]
    fn json_is_flat_and_parseable() {
        let text = json(&sample());
        let value: serde_json::Value = serde_json::from_str(&text).expect("valid json");
        assert_eq!(value["user"], "someone");
        assert!(value["score"].as_u64().is_some());
        assert!(value["findings"].as_array().expect("array").len() >= 2);
        assert_eq!(value["parts"][0]["name"], "code");
    }

    #[test]
    fn badge_is_a_self_contained_svg() {
        let svg = badge(&sample());
        assert!(svg.starts_with("<svg xmlns"));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("/100"));
        assert!(svg.contains("repoaudit"));
    }
}
