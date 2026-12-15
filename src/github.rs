//! A read-only GitHub API client: just the endpoints an audit needs.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repo {
    pub name: String,
    pub description: Option<String>,
    pub fork: bool,
    pub archived: bool,
    pub size_kb: u64,
    pub language: Option<String>,
    pub topics: Vec<String>,
    pub license: Option<String>,
    pub pushed_at: Option<String>,
    pub homepage: Option<String>,
    pub stars: u64,
}

impl Repo {
    /// GitHub's `size` lags behind fresh pushes and rounds small repos to zero, so a
    /// detected language counts as evidence of code too. An empty repo has neither.
    pub fn has_code(&self) -> bool {
        self.size_kb > 0 || self.language.is_some()
    }

    pub fn has_description(&self) -> bool {
        self.description
            .as_deref()
            .map(|text| text.trim().len() >= 15)
            .unwrap_or(false)
    }
}

pub struct Client {
    agent: ureq::Agent,
    token: Option<String>,
}

impl Client {
    pub fn new(token: Option<String>) -> Self {
        Client {
            agent: ureq::Agent::new_with_defaults(),
            token,
        }
    }

    /// Every public repo of `user`, following pagination.
    pub fn repos(&self, user: &str) -> Result<Vec<Repo>, String> {
        let mut all = Vec::new();
        for page in 1..=10 {
            let url = format!(
                "https://api.github.com/users/{user}/repos?per_page=100&page={page}&sort=pushed"
            );
            let body = self.get(&url)?;
            let parsed: Value =
                serde_json::from_str(&body).map_err(|error| format!("bad JSON: {error}"))?;
            let Some(items) = parsed.as_array() else {
                return Err(match parsed.get("message").and_then(Value::as_str) {
                    Some(message) => format!("GitHub says: {message}"),
                    None => "unexpected response from GitHub".to_string(),
                });
            };
            if items.is_empty() {
                break;
            }
            all.extend(items.iter().filter_map(repo_from_json));
            if items.len() < 100 {
                break;
            }
        }

        if all.is_empty() {
            return Err(format!("no public repositories found for {user}"));
        }
        Ok(all)
    }

    fn get(&self, url: &str) -> Result<String, String> {
        let mut request = self
            .agent
            .get(url)
            .header("User-Agent", "repoaudit")
            .header("Accept", "application/vnd.github+json");
        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }

        let mut response = request.call().map_err(|error| match error {
            ureq::Error::StatusCode(code) => match code {
                404 => "profile not found".to_string(),
                403 | 429 => "rate limited; set GITHUB_TOKEN to raise the limit".to_string(),
                other => format!("GitHub returned HTTP {other}"),
            },
            other => format!("request failed: {other}"),
        })?;

        response
            .body_mut()
            .read_to_string()
            .map_err(|error| format!("cannot read response: {error}"))
    }
}

/// Tolerant field access: a missing field is normal, a wrong type is not fatal.
pub fn repo_from_json(value: &Value) -> Option<Repo> {
    let name = value.get("name")?.as_str()?.to_string();
    Some(Repo {
        name,
        description: value
            .get("description")
            .and_then(Value::as_str)
            .map(str::to_string),
        fork: value.get("fork").and_then(Value::as_bool).unwrap_or(false),
        archived: value
            .get("archived")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        size_kb: value.get("size").and_then(Value::as_u64).unwrap_or(0),
        language: value
            .get("language")
            .and_then(Value::as_str)
            .map(str::to_string),
        topics: value
            .get("topics")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        license: value
            .get("license")
            .and_then(|license| license.get("spdx_id"))
            .and_then(Value::as_str)
            .map(str::to_string),
        pushed_at: value
            .get("pushed_at")
            .and_then(Value::as_str)
            .map(str::to_string),
        homepage: value
            .get("homepage")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_string),
        stars: value
            .get("stargazers_count")
            .and_then(Value::as_u64)
            .unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_full_repo_object() {
        let json: Value = serde_json::from_str(
            r#"{
                "name": "binpeek",
                "description": "Reads the structure of a binary",
                "fork": false,
                "archived": false,
                "size": 42,
                "language": "Rust",
                "topics": ["rust", "cli"],
                "license": {"spdx_id": "MIT"},
                "pushed_at": "2026-12-01T10:00:00Z",
                "homepage": "https://example.com",
                "stargazers_count": 7
            }"#,
        )
        .expect("valid json");

        let repo = repo_from_json(&json).expect("parses");
        assert_eq!(repo.name, "binpeek");
        assert_eq!(repo.license.as_deref(), Some("MIT"));
        assert_eq!(repo.topics, vec!["rust", "cli"]);
        assert!(repo.has_code());
        assert!(repo.has_description());
    }

    #[test]
    fn tolerates_missing_fields() {
        let json: Value = serde_json::from_str(r#"{"name": "bare"}"#).expect("valid json");
        let repo = repo_from_json(&json).expect("parses");
        assert_eq!(repo.name, "bare");
        assert_eq!(repo.size_kb, 0);
        assert!(!repo.has_code());
        assert!(!repo.has_description());
        assert!(repo.topics.is_empty());
        assert!(repo.license.is_none());
    }

    #[test]
    fn a_null_homepage_is_not_a_homepage() {
        let json: Value =
            serde_json::from_str(r#"{"name": "x", "homepage": "  "}"#).expect("valid json");
        assert!(repo_from_json(&json).expect("parses").homepage.is_none());
    }

    #[test]
    fn a_detected_language_counts_as_code() {
        let json: Value =
            serde_json::from_str(r#"{"name": "fresh", "size": 0, "language": "Rust"}"#)
                .expect("valid json");
        let repo = repo_from_json(&json).expect("parses");
        assert_eq!(repo.size_kb, 0);
        assert!(repo.has_code(), "linguist only runs on real content");
    }

    #[test]
    fn an_empty_repo_has_no_code() {
        let json: Value = serde_json::from_str(r#"{"name": "ghost", "size": 0, "language": null}"#)
            .expect("valid json");
        assert!(!repo_from_json(&json).expect("parses").has_code());
    }

    #[test]
    fn short_descriptions_do_not_count() {
        let json: Value =
            serde_json::from_str(r#"{"name": "x", "description": "todo"}"#).expect("valid json");
        assert!(!repo_from_json(&json).expect("parses").has_description());
    }
}
