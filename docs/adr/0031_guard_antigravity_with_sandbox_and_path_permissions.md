# Guard Antigravity with the sandbox and path permissions

## Context and Problem Statement

Adding the Antigravity CLI (`agy`) provider ([#256](https://github.com/furedea/agent-harness/issues/256))
means its hook registration and `settings.json` are files the agent's own tools can write, and its
`permissions` grammar has six rule kinds, no `edit_file(...)`, and no globs (a glob in a path rule
makes the sandbox fail to start). How should the harness keep hooks, settings, and credentials out of
the agent's reach?

## Considered Options

- Hooks only.
- The standard `--sandbox` for commands plus generated `permissions` rules for file tools, with hooks
    kept for what rules cannot express.

## Decision Outcome

Chosen option: "sandbox plus generated permissions", because hooks alone cannot stop the agent from
rewriting the hook registration that carries them.

- Only concrete files and directories are emitted.
- A secret path rule converts only when it names one location: `//x` becomes `/x`, `~` and `~/x` stay
    for the install or sync to expand, and a trailing `/**` names the directory. Any other glob and any
    project-relative pattern stays with the `PreToolUse` hook, so the source's `hooks.json` must register
    that guard under `antigravity`; generation does not check it, because failing every existing
    profile without the section would break installs before the hooks are supplied.
- A hook bundle adds specs under names of its own; a name a spec already has is rejected, so a bundle
    cannot switch off the built-in guard.
- `agy` reads absolute paths, so a sync, and an install whose prefix is the home directory, expand the
    leading `~` of path rules. A Nix build leaves them for the activation sync.
- The harness owns only `command(`, `read_file(` and `write_file(` entries of `permissions`, and every
    other top-level key the source settings declare. The mode, the sandbox, and every grant beyond the
    generated rules are the source's to declare. Settings and rules the source does not declare
    are the user's and are kept, and a source rule of another kind is added once. Every rule of the
    three owned kinds is the harness's, so one the user wants kept belongs in the source settings, as
    `Exec(` entries do for Devin. A source path rule that is relative or has a glob is rejected. `SandboxBypassDisabled` is not a settings key and is not managed.

### Consequences

- Good, because secret paths and shared command rules are enforced by `agy`'s own rules, which hold
    inside the sandbox, instead of only by the hooks that the agent's tools could rewrite.
- Bad, because glob secret patterns are enforced by hooks only, and the `PreToolUse` matcher scope,
    deny/ask/allow precedence, and `~/` interpretation are unverified in an authenticated session.
- Bad, because a shared command prefix that `agy` would read as a pattern (`regex:`, a lone `*`,
    or a parenthesis) has no `command(...)` rule and is left to the command guard hook, so a profile
    that registers no such hook for Antigravity loses that rule there. Failing the build instead
    would reject policies that are valid for every other provider.

## More Information

The harness generates only the secret path and command rules above. Protecting the hook registration
and settings, the sandbox, and credentials are source settings, as
[Limit the harness to rendering and installing](0032_limit_the_harness_to_rendering_and_installing.md)
decides.
