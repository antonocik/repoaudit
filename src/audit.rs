//! The rules. Everything here is pure: give it repos and a date, get a verdict.

use crate::github::Repo;

/// Repos that already exist as famous projects. A repo with one of these names that
/// is not a fork is almost always a placeholder, not a portfolio piece.
const FAMOUS: &[&str] = &[
    "react",
    "vue",
    "angular",
    "svelte",
    "next",
    "nuxt",
    "node",
    "deno",
    "go",
    "rust",
    "python",
    "typescript",
    "javascript",
    "linux",
    "kernel",
    "tensorflow",
    "pytorch",
    "vscode",
    "flutter",
    "docker",
    "kubernetes",
    "nginx",
    "redis",
    "postgres",
    "mysql",
    "mongodb",
    "ollama",
    "n8n",
    "yt-dlp",
    "awesome",
    "public-apis",
    "freecodecamp",
    "developer-roadmap",
    "coding-interview-university",
    "build-your-own-x",
    "system-design-primer",
    "ohmyzsh",
    "autogpt",
    "langchain",
    "llama",
    "stable-diffusion",
    "openclaw",
    "opencode",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    High,
    Medium,
    Low,
    Info,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::High => "high",
            Severity::Medium => "medium",
            Severity::Low => "low",
            Severity::Info => "info",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub plural: &'static str,
    pub singular: &'static str,
    pub advice: &'static str,
    pub severity: Severity,
    pub points: u32,
    pub repos: Vec<String>,
}

impl Finding {
    /// "8 repos have no topics" / "1 repo has no topics"
    pub fn headline(&self) -> String {
        let phrase = if self.repos.len() == 1 {
            self.singular
        } else {
            self.plural
        };
        format!("{} {phrase}", self.repos.len())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    pub name: &'static str,
    pub weight: u32,
    pub passed: usize,
    pub total: usize,
}

impl Part {
    pub fn earned(&self) -> u32 {
        if self.total == 0 {
            return self.weight;
        }
        ((self.weight as f64) * (self.passed as f64) / (self.total as f64)).round() as u32
    }

    pub fn share(&self) -> f64 {
        if self.total == 0 {
            1.0
        } else {
            self.passed as f64 / self.total as f64
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit {
    pub user: String,
    pub total: usize,
    pub original: usize,
    pub forks: usize,
    pub archived: usize,
    pub score: u32,
    pub parts: Vec<Part>,
    pub findings: Vec<Finding>,
    pub languages: Vec<(String, usize)>,
}

impl Audit {
    pub fn grade(&self) -> &'static str {
        match self.score {
            90..=100 => "portfolio",
            75..=89 => "solid",
            55..=74 => "needs work",
            35..=54 => "rough",
            _ => "not a portfolio",
        }
    }

    pub fn color(&self) -> &'static str {
        match self.score {
            90..=100 => "#2ea043",
            75..=89 => "#3fb950",
            55..=74 => "#d29922",
            35..=54 => "#db6d28",
            _ => "#da3633",
        }
    }
}

/// Audit a profile. `today` is days since 1970-01-01, passed in so results are
/// reproducible in tests.
pub fn audit(user: &str, repos: Vec<Repo>, today: i64) -> Audit {
    let total = repos.len();
    let forks = repos.iter().filter(|repo| repo.fork).count();
    let archived = repos.iter().filter(|repo| repo.archived).count();

    // Forks and archived repos are not your work, so they do not score.
    let graded: Vec<&Repo> = repos
        .iter()
        .filter(|repo| !repo.fork && !repo.archived)
        .collect();
    let original = graded.len();

    let code = graded.iter().filter(|repo| repo.has_code()).count();
    let described = graded.iter().filter(|repo| repo.has_description()).count();
    let tagged = graded.iter().filter(|repo| !repo.topics.is_empty()).count();
    let licensed = graded.iter().filter(|repo| repo.license.is_some()).count();
    let fresh = graded
        .iter()
        .filter(|repo| days_old(repo, today) < 730)
        .count();

    let collisions = graded
        .iter()
        .filter(|repo| squats_a_famous_name(repo))
        .count();
    let naming = original.saturating_sub(collisions);

    let parts = vec![
        Part {
            name: "code",
            weight: 25,
            passed: code,
            total: original,
        },
        Part {
            name: "description",
            weight: 20,
            passed: described,
            total: original,
        },
        Part {
            name: "topics",
            weight: 15,
            passed: tagged,
            total: original,
        },
        Part {
            name: "license",
            weight: 10,
            passed: licensed,
            total: original,
        },
        Part {
            name: "freshness",
            weight: 15,
            passed: fresh,
            total: original,
        },
        Part {
            name: "naming",
            weight: 15,
            passed: naming,
            total: original,
        },
    ];

    let score: u32 = parts.iter().map(Part::earned).sum();

    let mut findings = Vec::new();
    push_finding(
        &mut findings,
        "repos have no code",
        "repo has no code",
        "delete these or push the work",
        Severity::High,
        graded
            .iter()
            .filter(|repo| !repo.has_code())
            .map(|repo| repo.name.clone())
            .collect(),
        parts[0].weight - parts[0].earned(),
    );
    push_finding(
        &mut findings,
        "repos have no description",
        "repo has no description",
        "one sentence about what it does and why",
        Severity::High,
        graded
            .iter()
            .filter(|repo| !repo.has_description())
            .map(|repo| repo.name.clone())
            .collect(),
        parts[1].weight - parts[1].earned(),
    );
    push_finding(
        &mut findings,
        "repos have no topics",
        "repo has no topics",
        "3 to 6 topics make a repo findable in search",
        Severity::Medium,
        graded
            .iter()
            .filter(|repo| repo.topics.is_empty())
            .map(|repo| repo.name.clone())
            .collect(),
        parts[2].weight - parts[2].earned(),
    );
    push_finding(
        &mut findings,
        "repos have no license",
        "repo has no license",
        "without a license nobody may legally reuse your code",
        Severity::Medium,
        graded
            .iter()
            .filter(|repo| repo.license.is_none())
            .map(|repo| repo.name.clone())
            .collect(),
        parts[3].weight - parts[3].earned(),
    );
    push_finding(
        &mut findings,
        "repos are untouched for two years",
        "repo is untouched for two years",
        "archive them or refresh the README so they stop dating you",
        Severity::Low,
        graded
            .iter()
            .filter(|repo| days_old(repo, today) >= 730)
            .map(|repo| repo.name.clone())
            .collect(),
        parts[4].weight - parts[4].earned(),
    );
    push_finding(
        &mut findings,
        "repos are named after famous projects",
        "repo is named after a famous project",
        "this reads as padding; rename or delete, a fork is honest instead",
        Severity::High,
        graded
            .iter()
            .filter(|repo| squats_a_famous_name(repo))
            .map(|repo| repo.name.clone())
            .collect(),
        parts[5].weight - parts[5].earned(),
    );

    // The same description on several repos is the signature of copy-pasted filler.
    let mut repeated: Vec<String> = Vec::new();
    for repo in &graded {
        let Some(text) = repo.description.as_deref() else {
            continue;
        };
        let text = text.trim();
        if text.len() < 15 {
            continue;
        }
        let uses = graded
            .iter()
            .filter(|other| other.description.as_deref().map(str::trim) == Some(text))
            .count();
        if uses > 2 && !repeated.contains(&repo.name) {
            repeated.push(repo.name.clone());
        }
    }
    push_finding(
        &mut findings,
        "repos share one description",
        "repo shares its description",
        "identical descriptions look automated; describe each repo on its own",
        Severity::Medium,
        repeated,
        0,
    );

    findings.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then(b.repos.len().cmp(&a.repos.len()))
            .then(a.plural.cmp(b.plural))
    });

    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for repo in &graded {
        if let Some(language) = &repo.language {
            *counts.entry(language.clone()).or_insert(0) += 1;
        }
    }
    let mut languages: Vec<(String, usize)> = counts.into_iter().collect();
    languages.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    Audit {
        user: user.to_string(),
        total,
        original,
        forks,
        archived,
        score,
        parts,
        findings,
        languages,
    }
}

fn push_finding(
    findings: &mut Vec<Finding>,
    plural: &'static str,
    singular: &'static str,
    advice: &'static str,
    severity: Severity,
    repos: Vec<String>,
    points: u32,
) {
    if repos.is_empty() {
        return;
    }
    findings.push(Finding {
        plural,
        singular,
        advice,
        severity,
        points,
        repos,
    });
}

/// A famous name on a repo nobody has starred is a placeholder. The canonical
/// upstream (torvalds/linux, facebook/react) is popular, so stars let it pass.
pub fn squats_a_famous_name(repo: &Repo) -> bool {
    FAMOUS.contains(&repo.name.to_ascii_lowercase().as_str()) && repo.stars < 1_000
}

/// Days since the last push, saturating when the date is missing or in the future.
pub fn days_old(repo: &Repo, today: i64) -> i64 {
    match repo.pushed_at.as_deref().and_then(parse_date) {
        Some(days) => (today - days).max(0),
        None => i64::MAX,
    }
}

/// `2026-12-15T02:19:18Z` to days since the epoch.
pub fn parse_date(text: &str) -> Option<i64> {
    let date = text.get(0..10)?;
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// Howard Hinnant's civil calendar arithmetic, in reverse.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(
        name: &str,
        size: u64,
        description: Option<&str>,
        topics: &[&str],
        license: Option<&str>,
    ) -> Repo {
        Repo {
            name: name.to_string(),
            description: description.map(str::to_string),
            fork: false,
            archived: false,
            size_kb: size,
            language: Some("Rust".to_string()),
            topics: topics.iter().map(|topic| topic.to_string()).collect(),
            license: license.map(str::to_string),
            pushed_at: Some("2026-12-01T00:00:00Z".to_string()),
            homepage: None,
            stars: 0,
        }
    }

    fn today() -> i64 {
        parse_date("2026-12-15").expect("date")
    }

    #[test]
    fn a_clean_profile_scores_one_hundred() {
        let repos = vec![
            repo(
                "binpeek",
                40,
                Some("Reads the structure of a binary"),
                &["rust"],
                Some("MIT"),
            ),
            repo(
                "hexview",
                30,
                Some("Hex dump and byte level diff tool"),
                &["rust"],
                Some("MIT"),
            ),
        ];
        let result = audit("someone", repos, today());
        assert_eq!(result.score, 100);
        assert_eq!(result.grade(), "portfolio");
        assert!(result.findings.is_empty(), "got: {:?}", result.findings);
    }

    #[test]
    fn empty_repos_cost_the_most() {
        let mut ghost = repo(
            "ghost",
            0,
            Some("A project with nothing in it at all"),
            &["rust"],
            Some("MIT"),
        );
        ghost.language = None;
        let repos = vec![
            repo(
                "real",
                40,
                Some("A real project with real code"),
                &["rust"],
                Some("MIT"),
            ),
            ghost,
        ];
        let result = audit("someone", repos, today());
        assert_eq!(result.score, 88, "25 weight split over two repos");
        let finding = &result.findings[0];
        assert_eq!(finding.plural, "repos have no code");
        assert_eq!(finding.repos, vec!["ghost"]);
    }

    #[test]
    fn missing_metadata_is_reported_per_category() {
        let repos = vec![repo("bare", 10, None, &[], None)];
        let result = audit("someone", repos, today());
        let titles: Vec<&str> = result.findings.iter().map(|f| f.plural).collect();
        assert!(titles.contains(&"repos have no description"));
        assert!(titles.contains(&"repos have no topics"));
        assert!(titles.contains(&"repos have no license"));
        // code 25 + freshness 15 + naming 15; description, topics and license are lost.
        assert_eq!(result.score, 55);
    }

    #[test]
    fn forks_and_archived_repos_are_not_graded() {
        let mut fork = repo("react", 0, None, &[], None);
        fork.fork = true;
        let mut old = repo("legacy", 0, None, &[], None);
        old.archived = true;
        let repos = vec![
            repo(
                "mine",
                20,
                Some("Something I actually wrote"),
                &["rust"],
                Some("MIT"),
            ),
            fork,
            old,
        ];
        let result = audit("someone", repos, today());
        assert_eq!(result.total, 3);
        assert_eq!(result.original, 1);
        assert_eq!(result.forks, 1);
        assert_eq!(result.archived, 1);
        assert_eq!(result.score, 100);
    }

    #[test]
    fn famous_names_are_flagged() {
        let repos = vec![
            repo(
                "mine",
                20,
                Some("Something I actually wrote"),
                &["rust"],
                Some("MIT"),
            ),
            repo(
                "linux",
                0,
                Some("A placeholder claiming a famous name"),
                &["rust"],
                Some("MIT"),
            ),
            repo(
                "React",
                0,
                Some("Another placeholder with a famous name"),
                &["rust"],
                Some("MIT"),
            ),
        ];
        let result = audit("someone", repos, today());
        let naming = result
            .parts
            .iter()
            .find(|part| part.name == "naming")
            .expect("naming part");
        assert_eq!(naming.passed, 1);
        assert_eq!(naming.total, 3);
        let finding = result
            .findings
            .iter()
            .find(|finding| finding.plural == "repos are named after famous projects")
            .expect("flagged");
        assert_eq!(finding.repos, vec!["linux", "React"]);
    }

    #[test]
    fn stale_repos_lose_freshness_points() {
        let mut old = repo(
            "old",
            10,
            Some("A project from a previous life"),
            &["rust"],
            Some("MIT"),
        );
        old.pushed_at = Some("2020-01-01T00:00:00Z".to_string());
        let result = audit("someone", vec![old], today());
        assert!(result.score < 100);
        assert!(result
            .findings
            .iter()
            .any(|finding| finding.plural == "repos are untouched for two years"));
    }

    #[test]
    fn a_missing_push_date_counts_as_stale() {
        let mut repo = repo(
            "unknown",
            10,
            Some("No date on this one at all"),
            &["rust"],
            Some("MIT"),
        );
        repo.pushed_at = None;
        let result = audit("someone", vec![repo], today());
        assert!(result
            .findings
            .iter()
            .any(|finding| finding.plural.contains("two years")));
    }

    #[test]
    fn copy_pasted_descriptions_are_flagged() {
        let text = Some("Aplikasi web modern dengan fitur lengkap");
        let repos = vec![
            repo("a", 10, text, &["rust"], Some("MIT")),
            repo("b", 10, text, &["rust"], Some("MIT")),
            repo("c", 10, text, &["rust"], Some("MIT")),
            repo(
                "d",
                10,
                Some("A different description entirely"),
                &["rust"],
                Some("MIT"),
            ),
        ];
        let result = audit("someone", repos, today());
        let finding = result
            .findings
            .iter()
            .find(|finding| finding.plural == "repos share one description")
            .expect("flagged");
        assert_eq!(finding.repos.len(), 3);
    }

    #[test]
    fn the_canonical_upstream_is_not_padding() {
        let mut kernel = repo(
            "linux",
            3_000_000,
            Some("Linux kernel source tree"),
            &["kernel"],
            Some("GPL-2.0"),
        );
        kernel.stars = 200_000;
        let result = audit("torvalds", vec![kernel], today());
        assert!(!result
            .findings
            .iter()
            .any(|finding| finding.plural.contains("famous")));
    }

    #[test]
    fn headlines_agree_in_number() {
        let repos = vec![
            repo(
                "a",
                10,
                Some("A real project description here"),
                &["rust"],
                Some("MIT"),
            ),
            repo("b", 10, None, &["rust"], Some("MIT")),
        ];
        let result = audit("someone", repos, today());
        let finding = result
            .findings
            .iter()
            .find(|finding| finding.plural == "repos have no description")
            .expect("flagged");
        assert_eq!(finding.headline(), "1 repo has no description");
    }

    #[test]
    fn dates_parse_and_reject() {
        assert_eq!(parse_date("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_date("2026-12-15T02:19:18Z"), Some(20_802));
        assert_eq!(parse_date("2026-13-01"), None);
        assert_eq!(parse_date("not a date"), None);
        assert_eq!(parse_date("2026"), None);
    }

    #[test]
    fn languages_are_ranked() {
        let mut second = repo(
            "second",
            10,
            Some("Written in another language"),
            &["x"],
            Some("MIT"),
        );
        second.language = Some("Python".to_string());
        let repos = vec![
            repo(
                "first",
                10,
                Some("Written in Rust of course"),
                &["x"],
                Some("MIT"),
            ),
            second,
            repo(
                "third",
                10,
                Some("Also written in Rust here"),
                &["x"],
                Some("MIT"),
            ),
        ];
        let result = audit("someone", repos, today());
        assert_eq!(result.languages[0], ("Rust".to_string(), 2));
    }
}
