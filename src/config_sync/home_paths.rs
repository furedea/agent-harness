/// `rule` of the form `tool(~)` or `tool(~/path)` of a path tool with the home directory in place of `~`; any other rule is
/// returned as it is.
pub(super) fn expand_rule_home_paths(rule: &str, home: &str) -> String {
    match rule.split_once("(~") {
        Some((tool, path)) if is_path_tool(tool) && is_home_relative(path) => {
            format!("{tool}({home}{path}")
        }
        _ => rule.to_owned(),
    }
}

/// The tools whose target is a path; the target of any other, such as `command`, is text.
fn is_path_tool(tool: &str) -> bool {
    matches!(tool, "read_file" | "write_file")
}

/// What follows `~` in `tool(~...)`: nothing but the closing parenthesis, or a path below it.
fn is_home_relative(rest: &str) -> bool {
    rest == ")" || rest.starts_with('/')
}

/// `command` with every `~/` that starts a word outside quotes, or opens a quoted word, replaced
/// by `home/`.
pub(super) fn expand_command_home_paths(command: &str, home: &str) -> String {
    let mut quote_count = 0;
    let mut escaped = false;
    let mut expand_next = true;
    let mut expanded = String::new();
    for (index, character) in command.char_indices() {
        let expand_home = expand_next && command[index..].starts_with("~/");
        push_command_character(&mut expanded, character, expand_home.then_some(home));
        quote_count += usize::from(character == '"' && !escaped);
        expand_next = character == '"' && !escaped && quote_count % 2 == 1;
        escaped = character == '\\' && !escaped;
    }
    expanded
}

fn push_command_character(expanded: &mut String, character: char, home: Option<&str>) {
    if let Some(home) = home {
        expanded.push_str(home);
    } else {
        expanded.push(character);
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    fn bounded_text(bytes: &[u8], len: u8) -> &str {
        match core::str::from_utf8(bytes.get(..usize::from(len)).unwrap_or(&[])) {
            Ok(text) => text,
            Err(_) => "",
        }
    }

    /// Home expansion rewrites only the targets of the path tools, never a `command` target.
    /// One harness per length keeps every loop bound concrete: `read_file` is 9 bytes,
    /// `write_file` is 10, and no shorter name is a path tool.
    #[kani::proof]
    #[kani::unwind(12)]
    fn is_path_tool_accepts_only_read_file_at_nine_bytes() {
        let bytes: [u8; 9] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b'a'..=b'z' | b'_')));
        let text = bounded_text(&bytes, 9);

        kani::assert(
            is_path_tool(text) == (text == "read_file"),
            "only read_file and write_file are path tools",
        );
    }

    #[kani::proof]
    #[kani::unwind(12)]
    fn is_path_tool_accepts_only_write_file_at_ten_bytes() {
        let bytes: [u8; 10] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b'a'..=b'z' | b'_')));
        let text = bounded_text(&bytes, 10);

        kani::assert(
            is_path_tool(text) == (text == "write_file"),
            "only read_file and write_file are path tools",
        );
    }

    /// Eight bytes is the longest shorter length: string equality checks the length before
    /// any byte, so no shorter name can match a nine- or ten-byte literal either.
    #[kani::proof]
    #[kani::unwind(12)]
    fn is_path_tool_rejects_every_shorter_tool_name() {
        let bytes: [u8; 8] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b'a'..=b'z' | b'_')));
        let text = bounded_text(&bytes, 8);

        kani::assert(
            !is_path_tool(text),
            "only read_file and write_file are path tools",
        );
    }

    /// A home target is a bare `~` or a path below it, so `~user` and `~x` are never rewritten.
    /// One byte reaches the bare-`)` equality; three bytes reach a slash past the first byte.
    #[kani::proof]
    #[kani::unwind(8)]
    fn is_home_relative_accepts_only_a_bare_or_slash_home_target_at_one_byte() {
        let bytes: [u8; 1] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b')' | b'/' | b'a')));
        let text = bounded_text(&bytes, 1);

        kani::assert(
            is_home_relative(text) == (text == ")" || text.starts_with('/')),
            "only a bare or slash home target is home-relative",
        );
    }

    #[kani::proof]
    #[kani::unwind(8)]
    fn is_home_relative_accepts_only_a_bare_or_slash_home_target_at_three_bytes() {
        let bytes: [u8; 3] = kani::any();
        kani::assume(bytes.iter().all(|&byte| matches!(byte, b')' | b'/' | b'a')));
        let text = bounded_text(&bytes, 3);

        kani::assert(
            is_home_relative(text) == (text == ")" || text.starts_with('/')),
            "only a bare or slash home target is home-relative",
        );
    }
}
