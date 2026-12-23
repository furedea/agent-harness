use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::{file_op::FileOp, generation::permission_rule::PrefixRule, source_model::Source};

mod antigravity;

#[cfg(test)]
mod property_tests;

#[cfg(kani)]
mod kani_proofs;

pub(crate) use antigravity::{
    antigravity_allow_permissions, antigravity_ask_permissions, antigravity_deny_permissions,
};

/// The shared command permission rules of a source, parsed and validated once.
#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct CommandPermissions {
    version: u64,
    rules: Vec<Rule>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct Rule {
    decision: Decision,
    prefix: PrefixRule,
    justification: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Decision {
    Allow,
    Ask,
    Deny,
}

/// A command regex policy of a source, parsed and validated once.
#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct RegexPolicy {
    version: u64,
    rules: Vec<RegexRule>,
}

#[derive(Debug, Deserialize, Serialize)]
struct RegexRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    programs: Option<Vec<String>>,
    patterns: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exceptions: Option<Vec<String>>,
    justification: String,
}

impl CommandPermissions {
    /// Parses and validates the permissions `text` read from `path`.
    ///
    /// # Errors
    ///
    /// Returns an error naming `path` when the text is not valid command permissions.
    pub(crate) fn parse(path: &Path, text: &str) -> Result<Self> {
        let policy: Self = serde_json::from_str(text)
            .with_context(|| format!("failed to parse command permissions {}", path.display()))?;
        validate_policy(&policy)?;
        Ok(policy)
    }
}

impl RegexPolicy {
    /// Parses and validates the policy `text` read from `path`.
    ///
    /// # Errors
    ///
    /// Returns an error naming `path` when the text is not a valid command regex policy.
    pub(crate) fn parse(path: &Path, text: &str) -> Result<Self> {
        let policy: Self = serde_json::from_str(text)
            .with_context(|| format!("failed to parse command regex policy {}", path.display()))?;
        validate_regex_policy(&policy)?;
        Ok(policy)
    }
}

pub(crate) fn codex_rules_op(source: &Source, path: &Path) -> Result<FileOp> {
    Ok(FileOp::write(
        path,
        codex_rules(&source.command_permissions)?,
    ))
}

pub(crate) fn runtime_policy_op(source: &Source, path: &Path) -> Result<FileOp> {
    FileOp::write_json(path, &source.command_permissions)
}

pub(crate) fn forbidden_commands_op(source: &Source, path: &Path) -> Result<FileOp> {
    FileOp::write_json(path, &source.forbidden_commands)
}

pub(crate) fn claude_allow_permissions(source: &Source) -> Vec<String> {
    claude_permissions_for(&source.command_permissions, Decision::Allow)
}

pub(crate) fn claude_ask_permissions(source: &Source) -> Vec<String> {
    claude_permissions_for(&source.command_permissions, Decision::Ask)
}

pub(crate) fn claude_deny_permissions(source: &Source) -> Vec<String> {
    claude_permissions_for(&source.command_permissions, Decision::Deny)
}

fn claude_permissions_for(policy: &CommandPermissions, decision: Decision) -> Vec<String> {
    policy
        .rules
        .iter()
        .filter(|rule| rule.decision == decision)
        .map(|rule| rule.prefix.claude())
        .collect()
}

pub(crate) fn devin_permissions(source: &Source) -> serde_json::Value {
    let policy = &source.command_permissions;
    serde_json::json!({
        "allow": devin_permissions_for(policy, Decision::Allow),
        "ask": devin_permissions_for(policy, Decision::Ask),
        "deny": devin_permissions_for(policy, Decision::Deny),
    })
}

fn devin_permissions_for(policy: &CommandPermissions, decision: Decision) -> Vec<String> {
    policy
        .rules
        .iter()
        .filter(|rule| rule.decision == decision)
        .map(|rule| rule.prefix.devin())
        .collect()
}

fn validate_regex_policy(policy: &RegexPolicy) -> Result<()> {
    if policy.version != 1 {
        bail!(
            "unsupported command regex policy version: {}",
            policy.version
        );
    }
    for (index, rule) in policy.rules.iter().enumerate() {
        ensure!(
            !rule.patterns.is_empty() && !rule.patterns.iter().any(String::is_empty),
            "command regex policy rule {index} must contain non-empty patterns"
        );
        ensure!(
            !rule.justification.trim().is_empty(),
            "command regex policy rule {index} must have a non-empty justification"
        );
    }
    Ok(())
}

fn validate_policy(policy: &CommandPermissions) -> Result<()> {
    if policy.version != 1 {
        bail!(
            "unsupported command permissions version: {}",
            policy.version
        );
    }
    for (index, rule) in policy.rules.iter().enumerate() {
        validate_rule(index, rule)?;
    }

    Ok(())
}

fn validate_rule(index: usize, rule: &Rule) -> Result<()> {
    if rule.justification.trim().is_empty() {
        bail!("command permissions rule {index} must have a non-empty justification");
    }
    Ok(())
}

fn codex_rules(policy: &CommandPermissions) -> Result<String> {
    let mut content = String::from(
        "# Generated by agent-harness.\n# Keep command permissions shared so Claude and Codex cannot drift silently.\n\n",
    );

    for rule in &policy.rules {
        content.push_str(&codex_rule(rule)?);
        content.push('\n');
    }

    Ok(content)
}

fn codex_rule(rule: &Rule) -> Result<String> {
    Ok(format!(
        "prefix_rule(\n    pattern = {},\n    decision = \"{}\",\n    justification = {},\n)\n",
        serde_json::to_string(rule.prefix.tokens())?,
        decision_name(rule.decision),
        serde_json::to_string(&rule.justification)?,
    ))
}

fn decision_name(decision: Decision) -> &'static str {
    match decision {
        Decision::Allow => "allow",
        Decision::Ask => "prompt",
        Decision::Deny => "forbidden",
    }
}

#[cfg(test)]
mod tests;
