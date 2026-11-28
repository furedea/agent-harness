#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]
//! What a provider declares about the config the harness keeps in step with the rendered one.
//!
//! The declaration has two independent parts. The format says how the text is read and written;
//! the ownership says which parts of the config the harness writes. Everything outside the
//! declared ownership belongs to the user or the provider and is never touched. One engine in
//! `config_sync` applies any declaration to any format.

/// The text format of a provider's config file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfigFormat {
    Json,
    /// Edited in place, so comments and layout the user wrote survive a sync.
    Toml,
    Yaml,
}

/// What to do when the installed config does not exist yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WhenMissing {
    /// Start from an empty config.
    Create,
    /// The provider creates the file itself; leave it for it to initialize.
    Skip,
}

/// Which top-level keys of the rendered config the harness owns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeyScope {
    /// Every key the rendered config has.
    Every,
    /// Every key but these, which another claim owns.
    EveryExcept(&'static [&'static str]),
    /// Only these keys, whatever else the rendered config holds.
    Listed(&'static [&'static str]),
}

impl KeyScope {
    pub(crate) fn owns(self, key: &str) -> bool {
        match self {
            Self::Every => true,
            Self::EveryExcept(others) => !others.contains(&key),
            Self::Listed(keys) => keys.contains(&key),
        }
    }
}

/// What happens to an owned key that the rendered config no longer has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WhenAbsent {
    /// The installed value stays.
    Keep,
    /// The installed value is removed, so dropping a key from the source drops it from the config.
    Remove,
}

/// Which entries of a list the harness owns, and so replaces on every sync.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntryMatch {
    /// String entries that start with this prefix.
    StringPrefix(&'static str),
    /// String entries that start with any of these prefixes.
    AnyStringPrefix(&'static [&'static str]),
}

impl EntryMatch {
    pub(crate) fn matches_text(self, text: &str) -> bool {
        match self {
            Self::StringPrefix(prefix) => text.starts_with(prefix),
            Self::AnyStringPrefix(prefixes) => starts_with_any(text, prefixes),
        }
    }
}

fn starts_with_any(text: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|prefix| text.starts_with(prefix))
}

/// One part of a config the harness owns, addressed by the keys that lead to it.
///
/// Claims are applied in order. They must not overlap: a part owned by one claim is left out of
/// the others, as [`KeyScope::EveryExcept`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ownership {
    /// Top-level keys, each replaced by the rendered value as a whole.
    Keys {
        scope: KeyScope,
        when_absent: WhenAbsent,
    },
    /// The lists under the mapping at `path`: the entries that match are replaced by the rendered
    /// ones, and every other entry stays.
    Entries {
        path: &'static [&'static str],
        owned: EntryMatch,
    },
    /// The list at `path` keeps what is installed and gains the rendered entries it lacks.
    ListUnion { path: &'static [&'static str] },
    /// The entries of the mapping at `path`, each replaced individually; other entries stay.
    MappingEntries { path: &'static [&'static str] },
    /// The entries of the mapping at `path` that the rendered config has, plus those the
    /// previous sync wrote and the rendered config dropped. A sidecar file next to the config
    /// remembers which were written, so entries the user added are never removed.
    TrackedKeys {
        path: &'static [&'static str],
        sidecar: &'static str,
        /// Entries the harness managed before the sidecar existed, used while there is none.
        formerly_managed: &'static [&'static str],
    },
}

/// The mapping of a config that holds the MCP servers, and the form of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct McpMapping {
    pub(crate) path: &'static [&'static str],
    pub(crate) entry: McpEntry,
}

/// The form a provider reads a remote server in; a command server is `command`, `args`, and
/// `env` everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum McpEntry {
    /// `{"type": "http", "url": ...}`.
    TypedUrl,
    /// `{"url": ...}`.
    Url,
    /// `{"url": ..., "transport": "http"}`.
    UrlWithTransport,
    /// `{"serverUrl": ...}`.
    ServerUrl,
}

/// The file next to a config that records the entries the harness wrote.
pub(crate) const SIDECAR: &str = ".agent-harness-managed.json";

/// How installation keeps a provider's mutable config in step with the rendered one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ConfigSync {
    pub(crate) format: ConfigFormat,
    /// The parts the harness owns, applied in order.
    pub(crate) ownership: &'static [Ownership],
    pub(crate) when_missing: WhenMissing,
    /// Where the config holds the MCP servers, the one declaration of that place. The sync tracks
    /// the servers there in the [`SIDECAR`] so ones the user added stay, and leaves the mapping out
    /// of every [`Ownership::Keys`] claim.
    pub(crate) mcp_servers: Option<McpMapping>,
    /// Lists of shell commands whose leading `~/` words become the home directory on a sync.
    pub(crate) home_command_lists: &'static [&'static [&'static str]],
    /// Lists of tool rules such as `write_file(~/x)` whose argument starting with `~/` becomes
    /// the home directory on a sync, for tools that read absolute paths only.
    pub(crate) home_rule_lists: &'static [&'static [&'static str]],
}

impl ConfigSync {
    /// The file next to the config that records what the harness wrote, if any claim needs one.
    pub(crate) fn sidecar_file(&self) -> Option<&'static str> {
        let declared = self.ownership.iter().find_map(|claim| match claim {
            Ownership::TrackedKeys { sidecar, .. } => Some(*sidecar),
            Ownership::Keys { .. }
            | Ownership::Entries { .. }
            | Ownership::ListUnion { .. }
            | Ownership::MappingEntries { .. } => None,
        });
        declared.or(self.mcp_servers.map(|_| SIDECAR))
    }

    /// Whether a [`Ownership::Keys`] claim of `scope` owns the top-level `key`: never the key that
    /// leads to the MCP servers, which the sync tracks on its own.
    pub(crate) fn owns_key(&self, scope: KeyScope, key: &str) -> bool {
        scope.owns(key) && self.mcp_servers.and_then(|mcp| mcp.path.first()) != Some(&key)
    }

    /// Whether every key of the rendered config replaces the installed one.
    pub(crate) fn replaces_every_key(&self) -> bool {
        self.key_scopes().any(|scope| scope == KeyScope::Every)
    }

    fn key_scopes(&self) -> impl Iterator<Item = KeyScope> {
        self.ownership.iter().filter_map(Ownership::key_scope)
    }
}

impl Ownership {
    fn key_scope(&self) -> Option<KeyScope> {
        match self {
            Self::Keys { scope, .. } => Some(*scope),
            _ => None,
        }
    }
}
