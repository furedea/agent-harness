use std::path::PathBuf;

use super::*;
use crate::shell::fixtures::load_source;

fn write_forbidden_commands(source: &Path, path: &Path) -> Result<()> {
    crate::shell::execute(&[forbidden_commands_op(&load_source(source)?, path)?])
}

#[test]
fn codex_rules_include_allow_and_deny_prefixes() -> Result<()> {
    let root = test_root("codex_rules_include_allow_and_deny_prefixes")?;
    write_policy(&root)?;

    let content = codex_rules(&load_source(&root)?.command_permissions)?;

    assert!(content.contains(r#"pattern = ["cargo"]"#));
    assert!(content.contains(r#"decision = "allow""#));
    assert!(content.contains(r#"pattern = ["curl"]"#));
    assert!(content.contains(r#"decision = "forbidden""#));
    assert!(content.contains("Do not fetch remote scripts or content from Codex."));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn forbidden_commands_json_contains_fine_regex_rules() -> Result<()> {
    let root = test_root("forbidden_commands_json_contains_fine_regex_rules")?;
    write_file(
        &root.join("hooks/rules/forbidden_commands.json"),
        r#"{"version":1,"rules":[{"patterns":["^git add \\.$"],"justification":"No bulk staging."}]}"#,
    )?;

    let policy = load_source(&root)?.forbidden_commands;

    assert_eq!(policy.rules[0].patterns, [r"^git add \.$"]);
    assert_eq!(policy.rules[0].justification, "No bulk staging.");

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn generated_forbidden_commands_keep_every_source_rule_field() -> Result<()> {
    let root = test_root("generated_forbidden_commands_keep_every_source_rule_field")?;
    let source = serde_json::json!({
        "version": 1,
        "rules": [
            {
                "patterns": ["^git add \\."],
                "justification": "No bulk staging."
            },
            {
                "patterns": ["^herdr agent start .*--"],
                "exceptions": ["^herdr agent start [a-z]+ -- --model sonnet$"],
                "justification": "Restrict agent arguments."
            },
            {
                "programs": ["cargo", "uv"],
                "patterns": ["^uv run .*mutmut apply"],
                "justification": "Do not write mutants into the working tree."
            },
        ],
    });
    write_file(
        &root.join("hooks/rules/forbidden_commands.json"),
        &serde_json::to_string(&source)?,
    )?;
    let generated_path = root.join("generated.json");

    write_forbidden_commands(&root, &generated_path)?;

    let generated: serde_json::Value =
        serde_json::from_str(&crate::shell::fixtures::read_to_string(&generated_path)?)?;
    assert_eq!(generated, source);

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn runtime_command_permissions_contains_allow_and_deny_prefixes() -> Result<()> {
    let root = test_root("runtime_command_permissions_contains_allow_and_deny_prefixes")?;
    write_policy(&root)?;

    let value = serde_json::to_value(&load_source(&root)?.command_permissions)?;

    assert_eq!(value["version"], 1);
    assert!(has_rule(&value, "allow", &serde_json::json!(["cargo"])));
    assert!(has_rule(&value, "deny", &serde_json::json!(["curl"])));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

fn has_rule(policy: &serde_json::Value, decision: &str, prefix: &serde_json::Value) -> bool {
    let matches =
        |rule: &serde_json::Value| rule["decision"] == decision && rule["prefix"] == *prefix;
    policy["rules"]
        .as_array()
        .is_some_and(|rules| rules.iter().any(matches))
}

#[test]
fn claude_permissions_use_bash_prefix_syntax() -> Result<()> {
    let root = test_root("claude_permissions_use_bash_prefix_syntax")?;
    write_policy(&root)?;

    assert!(claude_allow_permissions(&load_source(&root)?).contains(&"Bash(cargo:*)".to_string()));
    assert!(claude_deny_permissions(&load_source(&root)?).contains(&"Bash(curl:*)".to_string()));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn ask_rules_render_as_claude_ask_permissions() -> Result<()> {
    let root = test_root("ask_rules_render_as_claude_ask_permissions")?;
    write_file(
        &root.join("command_permissions.json"),
        r#"{
  "version": 1,
  "rules": [{
    "decision": "ask",
    "prefix": ["git", "push"],
    "justification": "Publishing changes requires confirmation."
  }]
}
"#,
    )?;

    let permissions = claude_ask_permissions(&load_source(&root)?);

    assert_eq!(permissions, ["Bash(git push:*)"]);

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn devin_permissions_use_exec_prefix_syntax() -> Result<()> {
    let root = test_root("devin_permissions_use_exec_prefix_syntax")?;
    write_policy(&root)?;

    let permissions = devin_permissions(&load_source(&root)?);

    assert_eq!(permissions["allow"], serde_json::json!(["Exec(cargo)"]));
    assert_eq!(permissions["deny"], serde_json::json!(["Exec(curl)"]));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn devin_permissions_join_prefix_segments_with_spaces() -> Result<()> {
    let root = test_root("devin_permissions_join_prefix_segments_with_spaces")?;
    write_file(
        &root.join("command_permissions.json"),
        r#"{
  "version": 1,
  "rules": [{
    "decision": "ask",
    "prefix": ["git", "push"],
    "justification": "Publishing changes requires confirmation."
  }]
}
"#,
    )?;

    let permissions = devin_permissions(&load_source(&root)?);

    assert_eq!(permissions["ask"], serde_json::json!(["Exec(git push)"]));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn ask_rules_render_as_codex_prompt_decisions() -> Result<()> {
    let root = test_root("ask_rules_render_as_codex_prompt_decisions")?;
    write_file(
        &root.join("command_permissions.json"),
        r#"{
  "version": 1,
  "rules": [{
    "decision": "ask",
    "prefix": ["git", "push"],
    "justification": "Publishing changes requires confirmation."
  }]
}
"#,
    )?;

    let rules = codex_rules(&load_source(&root)?.command_permissions)?;

    assert!(rules.contains(r#"decision = "prompt""#));
    assert!(!rules.contains("match ="));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn read_policy_rejects_empty_prefixes() -> Result<()> {
    let root = test_root("read_policy_rejects_empty_prefixes")?;
    write_file(
        &root.join("command_permissions.json"),
        r#"{"version":1,"rules":[{"decision":"allow","prefix":[],"justification":"x"}]}"#,
    )?;

    let error = format!("{:#}", load_source(&root).unwrap_err());

    assert!(error.contains("non-empty"));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn read_policy_rejects_whitespace_inside_a_prefix_segment() -> Result<()> {
    let root = test_root("read_policy_rejects_whitespace_inside_a_prefix_segment")?;
    write_file(
        &root.join("command_permissions.json"),
        r#"{"version":1,"rules":[{"decision":"allow","prefix":["rm -rf"],"justification":"x"}]}"#,
    )?;

    let error = format!("{:#}", load_source(&root).unwrap_err());

    assert!(error.contains("whitespace"));

    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn parse_command_permissions_rejects_unsupported_version_and_blank_justification() {
    let bad_version = CommandPermissions::parse(
        Path::new("command_permissions.json"),
        r#"{"version":2,"rules":[]}"#,
    );
    assert!(bad_version.is_err());

    let blank_justification = CommandPermissions::parse(
        Path::new("command_permissions.json"),
        r#"{"version":1,"rules":[{"decision":"allow","prefix":["cargo"],"justification":"   "}]}"#,
    );
    assert!(blank_justification.is_err());
}

#[test]
fn parse_regex_policy_rejects_unsupported_version_empty_patterns_and_blank_justification() {
    for invalid in [
        r#"{"version":2,"rules":[]}"#,
        r#"{"version":1,"rules":[{"patterns":[],"justification":"x"}]}"#,
        r#"{"version":1,"rules":[{"patterns":[""],"justification":"x"}]}"#,
        r#"{"version":1,"rules":[{"patterns":["rm"],"justification":"  "}]}"#,
    ] {
        assert!(
            RegexPolicy::parse(Path::new("forbidden_commands.json"), invalid).is_err(),
            "{invalid}"
        );
    }
}

fn test_root(name: &str) -> Result<PathBuf> {
    let root = crate::unique_temp_dir(&format!("agent-harness-{name}"));
    crate::shell::fixtures::create_dir_all(&root)?;
    Ok(root)
}

fn write_policy(root: &Path) -> Result<()> {
    write_file(
        &root.join("command_permissions.json"),
        r#"{
  "version": 1,
  "rules": [
    {
      "decision": "allow",
      "prefix": ["cargo"],
      "justification": "Allowed by the shared agent command permissions."
    },
    {
      "decision": "deny",
      "prefix": ["curl"],
      "justification": "Do not fetch remote scripts or content from Codex."
    }
  ]
}
"#,
    )
}

fn write_file(path: &Path, content: &str) -> Result<()> {
    path.parent()
        .map(crate::shell::fixtures::create_dir_all)
        .transpose()?;
    crate::shell::fixtures::write(path, content)?;
    Ok(())
}
