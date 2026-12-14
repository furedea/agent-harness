#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value};

use crate::{
    config_sync::codec::Json,
    generation::permission_rule::PathAccess,
    generation::{
        GenerationContext, claude_permissions::PermissionRules, command_permissions,
        secret_path_policy,
    },
};

/// The Antigravity settings: the source settings with the generated parts merged in.
///
/// `agy` reads `permissions` rules for six resource kinds, takes absolute paths only, and fails
/// to start the sandbox on a glob, so every path rule here is a concrete file or directory.
/// Patterns that need a glob stay enforced by the `PreToolUse` hook. The mode, the sandbox, and
/// every grant beyond the source rules are the source's to declare.
pub(crate) fn settings_for_runtime(context: GenerationContext<'_>, source: &Json) -> Result<Json> {
    let mut settings = source.clone().into_value();
    let root = settings
        .as_object_mut()
        .context("Antigravity settings root must be a JSON object")?;
    merge_permissions(root, context)?;
    Json::from_value(settings)
}

fn merge_permissions(root: &mut Map<String, Value>, context: GenerationContext<'_>) -> Result<()> {
    let source = context.source;
    let permissions = root
        .entry("permissions".to_owned())
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .context("permissions must be a JSON object")?;
    let mut rules = PermissionRules::parse(permissions)?;

    rules.extend_allow(command_permissions::antigravity_allow_permissions(source));
    rules.extend_ask(command_permissions::antigravity_ask_permissions(source));
    rules.extend_deny(command_permissions::antigravity_deny_permissions(source));
    rules.extend_deny(
        secret_path_policy::antigravity_denied_paths(source, PathAccess::Read)
            .into_iter()
            .map(|path| read_file_rule(&path)),
    );
    rules.extend_deny(
        secret_path_policy::antigravity_denied_paths(source, PathAccess::Write)
            .into_iter()
            .map(|path| write_file_rule(&path)),
    );
    rules.write_into(permissions);
    reject_unusable_path_rules(permissions)
}

/// Fails on a `read_file(...)` or `write_file(...)` rule, from the source or generated from a
/// path with a parenthesis or glob character, that `agy` cannot start with: it takes
/// absolute paths, and a glob makes the sandbox fail to start.
fn reject_unusable_path_rules(permissions: &Map<String, Value>) -> Result<()> {
    let mut rules = ["allow", "ask", "deny"]
        .iter()
        .filter_map(|list| permissions.get(*list)?.as_array())
        .flatten()
        .filter_map(Value::as_str);
    match rules.find(|rule| is_unusable_path_rule(rule)) {
        Some(rule) => bail!(
            "the Antigravity rule {rule:?} must be `tool(path)` with an absolute path or one starting with ~/ \
             and no glob; agy fails to start its sandbox on a glob"
        ),
        None => Ok(()),
    }
}

fn is_unusable_path_rule(rule: &str) -> bool {
    let Some(wrapped) = rule
        .strip_prefix("read_file(")
        .or_else(|| rule.strip_prefix("write_file("))
    else {
        return false;
    };
    let Some(path) = wrapped.strip_suffix(')') else {
        return true;
    };
    let is_anchored = path.starts_with('/') || path == "~" || path.starts_with("~/");
    path.contains(['*', '?', '[', ']', '{', '}', '(', ')']) || !is_anchored
}

pub(crate) fn read_file_rule(path: &str) -> String {
    format!("read_file({path})")
}

fn write_file_rule(path: &str) -> String {
    format!("write_file({path})")
}

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    fn bounded_text(bytes: &[u8], len: usize) -> &str {
        core::str::from_utf8(bytes.get(..len).unwrap_or(&[])).unwrap_or_default()
    }

    /// A byte of a closed template: a letter or `_`, a path separator or `~`, or any of the
    /// glob or parenthesis characters a path rule must reject.
    fn is_closed_template_byte(byte: u8) -> bool {
        matches!(
            byte,
            b'a'..=b'z'
                | b'_'
                | b'('
                | b')'
                | b'/'
                | b'~'
                | b'*'
                | b'?'
                | b'['
                | b']'
                | b'{'
                | b'}'
        )
    }

    /// A byte of an unclosed template: as above, but never `)`, so no path byte closes the rule.
    fn is_unclosed_template_byte(byte: u8) -> bool {
        matches!(
            byte,
            b'a'..=b'z' | b'_' | b'(' | b'/' | b'~' | b'*' | b'?' | b'[' | b']' | b'{' | b'}'
        )
    }

    /// `agy` fails to start on a glob or a non-absolute path in a `read_file`/`write_file` rule,
    /// so such a rule must be reported unusable, and a usable path rule must be `tool(path)`
    /// with an absolute or `~/` path and no glob or parenthesis. Only the path is symbolic,
    /// with the prefix and closing paren concrete: two path bytes already reach every
    /// anchored and glob branch, and the alphabet holds every glob character.
    #[kani::proof]
    #[kani::unwind(20)]
    fn is_unusable_path_rule_flags_globs_and_unanchored_paths_in_read_file_rules() {
        let bytes: [u8; 13] = kani::any();
        let path_len: u8 = kani::any();
        kani::assume(path_len <= 2);
        let len = 11 + usize::from(path_len);
        kani::assume(bytes.get(..10) == Some(b"read_file(".as_slice()));
        kani::assume(bytes.get(len - 1) == Some(&b')'));
        kani::assume(bytes.iter().all(|&byte| is_closed_template_byte(byte)));
        let text = bounded_text(&bytes, len);
        let path = core::str::from_utf8(bytes.get(10..len - 1).unwrap_or(&[])).unwrap_or_default();
        let expected = path.contains(['*', '?', '[', ']', '{', '}', '(', ')'])
            || !(path.starts_with('/') || path == "~" || path.starts_with("~/"));

        kani::assert(
            is_unusable_path_rule(text) == expected,
            "a path rule is unusable exactly when it is not tool(absolute path) without a glob",
        );
    }

    /// The `write_file` twin of the read-file template above.
    #[kani::proof]
    #[kani::unwind(20)]
    fn is_unusable_path_rule_flags_globs_and_unanchored_paths_in_write_file_rules() {
        let bytes: [u8; 14] = kani::any();
        let path_len: u8 = kani::any();
        kani::assume(path_len <= 2);
        let len = 12 + usize::from(path_len);
        kani::assume(bytes.get(..11) == Some(b"write_file(".as_slice()));
        kani::assume(bytes.get(len - 1) == Some(&b')'));
        kani::assume(bytes.iter().all(|&byte| is_closed_template_byte(byte)));
        let text = bounded_text(&bytes, len);
        let path = core::str::from_utf8(bytes.get(11..len - 1).unwrap_or(&[])).unwrap_or_default();
        let expected = path.contains(['*', '?', '[', ']', '{', '}', '(', ')'])
            || !(path.starts_with('/') || path == "~" || path.starts_with("~/"));

        kani::assert(
            is_unusable_path_rule(text) == expected,
            "a path rule is unusable exactly when it is not tool(absolute path) without a glob",
        );
    }

    /// A path rule the closing paren never ends is unusable whatever its path: the alphabet
    /// has no `)`, so no path byte can close the rule.
    #[kani::proof]
    #[kani::unwind(20)]
    fn is_unusable_path_rule_flags_read_file_rules_without_a_closing_paren() {
        let bytes: [u8; 12] = kani::any();
        let path_len: u8 = kani::any();
        kani::assume(path_len <= 2);
        let len = 10 + usize::from(path_len);
        kani::assume(bytes.get(..10) == Some(b"read_file(".as_slice()));
        kani::assume(bytes.iter().all(|&byte| is_unclosed_template_byte(byte)));
        let text = bounded_text(&bytes, len);

        kani::assert(
            is_unusable_path_rule(text),
            "a path rule without a closing paren is unusable",
        );
    }

    /// The `write_file` twin of the unclosed read-file template above.
    #[kani::proof]
    #[kani::unwind(20)]
    fn is_unusable_path_rule_flags_write_file_rules_without_a_closing_paren() {
        let bytes: [u8; 13] = kani::any();
        let path_len: u8 = kani::any();
        kani::assume(path_len <= 2);
        let len = 11 + usize::from(path_len);
        kani::assume(bytes.get(..11) == Some(b"write_file(".as_slice()));
        kani::assume(bytes.iter().all(|&byte| is_unclosed_template_byte(byte)));
        let text = bounded_text(&bytes, len);

        kani::assert(
            is_unusable_path_rule(text),
            "a path rule without a closing paren is unusable",
        );
    }
}
