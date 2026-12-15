use super::*;

/// The execpolicy rendering of a decision: `ask` must read `prompt`, never `allow`, or a
/// confirmation rule would silently auto-approve the command.
#[kani::proof]
#[kani::unwind(12)]
fn decision_name_renders_each_decision_as_codex_reads_it() {
    let code: u8 = kani::any();
    kani::assume(code < 3);
    let (decision, expected) = match code {
        0 => (Decision::Allow, "allow"),
        1 => (Decision::Ask, "prompt"),
        _ => (Decision::Deny, "forbidden"),
    };

    kani::assert(
        decision_name(decision) == expected,
        "each decision renders as its Codex execpolicy name",
    );
}
