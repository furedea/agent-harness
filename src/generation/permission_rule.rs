//! Validated permission rule values and their per-provider renderers.
//!
//! Rules are parsed once at the source boundary so every provider renders the same meaning.

use anyhow::{Result, ensure};

use serde::{Deserialize, Serialize};

/// A command prefix split into tokens, none of which is empty or contains whitespace.
///
/// Whitespace inside a token would read as several tokens in providers that join with spaces and
/// as one token in providers that keep a list, so it is rejected when parsing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub(crate) struct PrefixRule(Vec<String>);

impl PrefixRule {
    pub(crate) fn tokens(&self) -> &[String] {
        &self.0
    }

    pub(crate) fn claude(&self) -> String {
        format!("Bash({}:*)", self.0.join(" "))
    }

    /// The `command(...)` rule of `agy`, which reads a target starting with `regex:` as a regular
    /// expression and a lone `*` as every command, and parentheses delimit the rule, so none of these
    /// can name a literal prefix.
    pub(crate) fn antigravity(&self) -> Result<String> {
        let target = self.0.join(" ");
        ensure!(
            !target.starts_with("regex:") && target != "*" && !target.contains(['(', ')']),
            "command prefix {target:?} has a special meaning in an Antigravity command rule"
        );
        Ok(format!("command({target})"))
    }

    pub(crate) fn devin(&self) -> String {
        format!("Exec({})", self.0.join(" "))
    }
}

impl TryFrom<Vec<String>> for PrefixRule {
    type Error = anyhow::Error;

    fn try_from(tokens: Vec<String>) -> Result<Self> {
        ensure!(!tokens.is_empty(), "prefix must be non-empty");
        tokens.iter().try_for_each(|token| validate_token(token))?;
        Ok(Self(tokens))
    }
}

fn validate_token(token: &str) -> Result<()> {
    ensure!(!token.is_empty(), "prefix contains an empty segment");
    ensure!(
        !token.chars().any(char::is_whitespace),
        "prefix segment {token:?} must not contain whitespace"
    );
    Ok(())
}

impl From<PrefixRule> for Vec<String> {
    fn from(rule: PrefixRule) -> Self {
        rule.0
    }
}

/// A path pattern that can sit inside a tool permission such as `Read(...)`.
///
/// Parentheses end the tool argument early, so they are rejected when parsing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub(crate) struct PathPattern(String);

impl PathPattern {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// Renders the pattern as a Codex `[permissions.<profile>.filesystem]` entry denying all
    /// access (`none`), for a rule that denies reads.
    ///
    /// Codex accepts a glob key only with `none`, and only as an absolute or `~/` key or as a
    /// subpath under `:workspace_roots`, so a pattern it cannot express is an error instead of
    /// a config Codex would reject. A rule that only denies writes has no Codex entry: Codex's
    /// permissions apply to every process the agent starts, and the harness's own scripts write
    /// those paths.
    ///
    /// # Errors
    ///
    /// Returns an error when the pattern is not a path Codex can address.
    pub(crate) fn codex_denied_read(&self) -> Result<CodexFilesystemEntry> {
        let (scope, path) = codex_location(self.as_str())?;
        Ok(CodexFilesystemEntry { scope, path })
    }
}

impl TryFrom<String> for PathPattern {
    type Error = anyhow::Error;

    fn try_from(pattern: String) -> Result<Self> {
        ensure!(!pattern.trim().is_empty(), "path pattern must not be empty");
        ensure!(
            !pattern.contains(['(', ')']),
            "path pattern {pattern:?} must not contain parentheses"
        );
        Ok(Self(pattern))
    }
}

/// Which file operation a path rule governs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathAccess {
    Read,
    Write,
}

/// A path pattern paired with the access it governs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PathRule {
    pattern: PathPattern,
    access: PathAccess,
}

impl PathRule {
    pub(crate) fn new(pattern: PathPattern, access: PathAccess) -> Self {
        Self { pattern, access }
    }

    pub(crate) fn claude(&self) -> String {
        let tool = match self.access {
            PathAccess::Read => "Read",
            PathAccess::Write => "Edit",
        };
        format!("{tool}({})", self.pattern.as_str())
    }
}

/// Where Codex resolves a filesystem entry's path from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodexScope {
    Absolute,
    WorkspaceRoots,
}

/// A Codex filesystem entry that denies all access (`none`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CodexFilesystemEntry {
    pub(crate) scope: CodexScope,
    pub(crate) path: String,
}

/// Claude writes a project-relative path as `./secrets/**`, and a directory may end in `/`; both
/// name the same path without them.
fn normalized_pattern(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    let trimmed = if trimmed.is_empty() { path } else { trimmed };
    trimmed.strip_prefix("./").unwrap_or(trimmed)
}

/// Resolves a Claude-style pattern to where and how Codex matches it.
///
/// Claude reads `//x` as absolute, `/x` as relative to the project, and a slash-free relative
/// pattern as matching at any depth. Codex only has absolute and `~/` keys and
/// `:workspace_roots` subpaths, so `/x` is rejected as ambiguous and a slash-free pattern gets a
/// `**/` prefix so it still matches at any depth.
fn codex_location(path: &str) -> Result<(CodexScope, String)> {
    ensure!(
        !path.contains(['{', '}']),
        "Codex does not expand braces, so {path:?} would match a literal name; list each path as its own rule"
    );
    let path = normalized_pattern(path);
    if let Some(absolute) = path.strip_prefix("//") {
        return Ok((CodexScope::Absolute, format!("/{absolute}")));
    }
    ensure!(
        !path.starts_with('/'),
        "{path:?} is ambiguous: write // for an absolute path or drop the leading / for a project path"
    );
    if path == "~" || path.starts_with("~/") {
        return Ok((CodexScope::Absolute, path.to_owned()));
    }
    ensure!(
        !path.split('/').any(|part| matches!(part, "" | "." | "..")),
        "Codex needs {path:?} to be absolute, start with ~/, or be a descendant of the workspace without . or .. parts"
    );
    if path.contains('/') {
        return Ok((CodexScope::WorkspaceRoots, path.to_owned()));
    }
    Ok((CodexScope::WorkspaceRoots, format!("**/{path}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefix(tokens: &[&str]) -> Result<PrefixRule> {
        PrefixRule::try_from(tokens.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn prefix_renders_per_provider() -> Result<()> {
        let rule = prefix(&["git", "push"])?;

        assert_eq!(rule.claude(), "Bash(git push:*)");
        assert_eq!(rule.devin(), "Exec(git push)");
        assert_eq!(rule.tokens(), ["git", "push"]);
        Ok(())
    }

    #[test]
    fn antigravity_prefix_renders_a_command_rule() -> Result<()> {
        assert_eq!(
            prefix(&["git", "push"])?.antigravity()?,
            "command(git push)"
        );
        assert_eq!(prefix(&["regexp:x"])?.antigravity()?, "command(regexp:x)");
        Ok(())
    }

    #[test]
    fn antigravity_rejects_a_prefix_it_would_read_as_a_pattern() -> Result<()> {
        assert!(prefix(&["*"])?.antigravity().is_err());
        assert!(prefix(&["regex:^.*$"])?.antigravity().is_err());
        assert!(prefix(&["regex:a", "b"])?.antigravity().is_err());
        assert!(prefix(&["tool)"])?.antigravity().is_err());
        assert!(prefix(&["git", "(x"])?.antigravity().is_err());
        assert!(prefix(&["ls", "*"])?.antigravity().is_ok());
        Ok(())
    }

    #[test]
    fn prefix_rejects_empty_list_and_empty_segment() {
        assert!(prefix(&[]).is_err());
        assert!(prefix(&["git", ""]).is_err());
    }

    #[test]
    fn prefix_rejects_whitespace_inside_a_segment() {
        let error = prefix(&["rm -rf"]).unwrap_err().to_string();

        assert!(error.contains("whitespace"));
        assert!(prefix(&["git\tpush"]).is_err());
    }

    #[test]
    fn prefix_deserializes_and_serializes_as_a_token_list() -> Result<()> {
        let rule: PrefixRule = serde_json::from_str(r#"["git","push"]"#)?;

        assert_eq!(serde_json::to_string(&rule)?, r#"["git","push"]"#);
        assert!(serde_json::from_str::<PrefixRule>(r#"["rm -rf"]"#).is_err());
        Ok(())
    }

    #[test]
    fn path_pattern_rejects_empty_and_parentheses() {
        assert!(PathPattern::try_from(" ".to_owned()).is_err());
        assert!(PathPattern::try_from("a(b".to_owned()).is_err());
        assert!(PathPattern::try_from("a)b".to_owned()).is_err());
        assert!(PathPattern::try_from("~/.ssh/**".to_owned()).is_ok());
    }

    #[test]
    fn path_rule_renders_read_and_edit_for_claude() -> Result<()> {
        let pattern = PathPattern::try_from(".env*".to_owned())?;

        assert_eq!(
            PathRule::new(pattern.clone(), PathAccess::Read).claude(),
            "Read(.env*)"
        );
        assert_eq!(
            PathRule::new(pattern, PathAccess::Write).claude(),
            "Edit(.env*)"
        );
        Ok(())
    }

    fn codex_entry(pattern: &str) -> Result<CodexFilesystemEntry> {
        PathPattern::try_from(pattern.to_owned())?.codex_denied_read()
    }

    #[test]
    fn codex_denied_read_is_none() -> Result<()> {
        let entry = codex_entry("~/.ssh/**")?;

        assert_eq!(
            (entry.scope, entry.path.as_str()),
            (CodexScope::Absolute, "~/.ssh/**")
        );
        assert_eq!(codex_entry("//etc/hosts")?.path, "/etc/hosts");
        Ok(())
    }

    #[test]
    fn codex_relative_patterns_scope_to_the_workspace() -> Result<()> {
        let nested = codex_entry("secrets/**")?;
        let any_depth = codex_entry(".env*")?;

        assert_eq!(nested.scope, CodexScope::WorkspaceRoots);
        assert_eq!(nested.path, "secrets/**");
        assert_eq!(any_depth.path, "**/.env*");
        assert_eq!(codex_entry("./secrets/**")?.path, "secrets/**");
        assert_eq!(codex_entry("secrets/")?.path, "**/secrets");
        assert_eq!(codex_entry("./.env")?.path, "**/.env");
        assert!(codex_entry("secrets/{prod,staging}.json").is_err());
        assert!(codex_entry("../x").is_err());
        assert!(codex_entry("/x").is_err());
        Ok(())
    }

    proptest::proptest! {
        #[test]
        fn prefix_rule_accepts_exactly_nonempty_whitespace_free_tokens(
            tokens in proptest::collection::vec("[a-zA-Z0-9_*.:/ \\t-]{0,4}", 0..=4),
        ) {
            let valid = !tokens.is_empty()
                && tokens.iter().all(|token| {
                    !token.is_empty() && !token.chars().any(char::is_whitespace)
                });
            let rule = PrefixRule::try_from(tokens.clone());

            assert_eq!(rule.is_ok(), valid);
            if let Ok(rule) = rule {
                assert_eq!(rule.tokens(), tokens.as_slice());
                let joined = tokens.join(" ");
                let claude = rule.claude();
                let claude_inner = claude
                    .strip_prefix("Bash(")
                    .and_then(|rest| rest.strip_suffix(":*)"));
                assert_eq!(claude_inner, Some(joined.as_str()));
                let devin = rule.devin();
                let devin_inner = devin
                    .strip_prefix("Exec(")
                    .and_then(|rest| rest.strip_suffix(')'));
                assert_eq!(devin_inner, Some(joined.as_str()));
                let serialized = serde_json::to_string(&rule).unwrap();
                assert_eq!(
                    serde_json::from_str::<PrefixRule>(&serialized).unwrap(),
                    rule
                );
            }
        }

        #[test]
        fn antigravity_accepts_exactly_prefixes_without_special_meaning(
            tokens in proptest::collection::vec("[a-zA-Z0-9_*.:/()=-]{1,5}", 1..=3),
        ) {
            let rule = PrefixRule::try_from(tokens.clone()).unwrap();
            let joined = tokens.join(" ");
            let special = joined.starts_with("regex:")
                || joined == "*"
                || joined.contains(['(', ')']);

            match rule.antigravity() {
                Ok(rendered) => {
                    assert!(!special);
                    let inner = rendered
                        .strip_prefix("command(")
                        .and_then(|rest| rest.strip_suffix(')'));
                    assert_eq!(inner, Some(joined.as_str()));
                }
                Err(_) => assert!(special),
            }
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// `normalized_pattern` drops trailing slashes and one leading `./`, so a result that still
    /// ends in `/` is a pattern of only slashes (the fallback for an all-slash input) and the
    /// result is never longer than the input. Six concrete bytes reach every branch: an
    /// all-slash fallback, a trailing-slash run, and a `./` prefix.
    #[kani::proof]
    #[kani::unwind(12)]
    fn normalized_pattern_never_gains_a_trailing_slash() {
        let bytes: [u8; 6] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b'a' | b'.' | b'/')));
        let text = match core::str::from_utf8(&bytes) {
            Ok(text) => text,
            Err(_) => "",
        };

        let normalized = normalized_pattern(text);

        kani::assert(
            normalized.len() <= text.len(),
            "normalized pattern is no longer than its input",
        );
        kani::assert(
            !normalized.ends_with('/') || normalized.bytes().all(|byte| byte == b'/'),
            "only an all-slash pattern still ends in a slash",
        );
    }
}
