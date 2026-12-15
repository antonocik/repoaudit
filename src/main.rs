use std::io::Write;
use std::process::ExitCode;

use repoaudit::{audit, report, Client, Repo};

const USAGE: &str = "\
repoaudit - read a GitHub profile like a portfolio

USAGE:
    repoaudit <user> [options]

OPTIONS:
    --json              print the audit as JSON
    --badge             print an SVG badge for a profile README
    --from-file <path>  audit a saved API response instead of the network
    --token <token>     GitHub token (default: $GITHUB_TOKEN)
    --fail-under <n>    exit 1 when the score is below n, for CI

The audit is read-only. It never changes anything on the account.

WHAT IT CHECKS
    repos with no code, missing descriptions, missing topics, missing licenses,
    repos untouched for two years, and repos named after famous projects.

EXAMPLES
    repoaudit torvalds
    repoaudit yourname --json | jq .score
    repoaudit yourname --badge > profile-score.svg
    GITHUB_TOKEN=... repoaudit yourname --fail-under 80
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    let json = args.iter().any(|arg| arg == "--json");
    let badge = args.iter().any(|arg| arg == "--badge");
    let from_file = flag(&args, "--from-file");
    let token = flag(&args, "--token").or_else(|| std::env::var("GITHUB_TOKEN").ok());
    let fail_under: Option<u32> = match flag(&args, "--fail-under") {
        Some(raw) => match raw.parse() {
            Ok(value) => Some(value),
            Err(_) => return fail("--fail-under needs a number"),
        },
        None => None,
    };

    let user = match args
        .iter()
        .enumerate()
        .filter(|(index, arg)| {
            !arg.starts_with("--")
                && !matches!(
                    args.get(index.wrapping_sub(1)).map(String::as_str),
                    Some("--from-file") | Some("--token") | Some("--fail-under")
                )
        })
        .map(|(_, arg)| arg.clone())
        .next()
    {
        Some(user) => user,
        None => return fail("no user given"),
    };

    let repos: Vec<Repo> = match from_file {
        Some(path) => match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<serde_json::Value>(&text) {
                Ok(value) => value
                    .as_array()
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(repoaudit::github::repo_from_json)
                            .collect()
                    })
                    .unwrap_or_default(),
                Err(error) => return fail(&format!("{path}: bad JSON: {error}")),
            },
            Err(error) => return fail(&format!("cannot read {path}: {error}")),
        },
        None => match Client::new(token).repos(&user) {
            Ok(repos) => repos,
            Err(message) => return fail(&message),
        },
    };

    if repos.is_empty() {
        return fail(&format!("no repositories to audit for {user}"));
    }

    let today = days_since_epoch();
    let result = audit(&user, repos, today);

    let output = if json {
        report::json(&result)
    } else if badge {
        report::badge(&result)
    } else {
        report::text(&result)
    };
    emit(&output);

    match fail_under {
        Some(threshold) if result.score < threshold => {
            eprintln!(
                "repoaudit: score {} is below the required {}",
                result.score, threshold
            );
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|arg| arg == name)
        .and_then(|index| args.get(index + 1))
        .cloned()
}

fn days_since_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| (elapsed.as_secs() / 86_400) as i64)
        .unwrap_or(0)
}

fn fail(message: &str) -> ExitCode {
    eprintln!("repoaudit: {message}");
    eprintln!("try: repoaudit --help");
    ExitCode::FAILURE
}

fn emit(text: &str) {
    let mut stdout = std::io::stdout().lock();
    if let Err(error) = write!(stdout, "{text}") {
        if error.kind() == std::io::ErrorKind::BrokenPipe {
            std::process::exit(0);
        }
    }
    if !text.ends_with('\n') {
        let _ = writeln!(stdout);
    }
}
