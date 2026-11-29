#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]

pub(crate) use super::id::ProviderId;
pub(crate) use super::ownership::{
    ConfigFormat, ConfigSync, EntryMatch, KeyScope, Ownership, SIDECAR, WhenAbsent, WhenMissing,
};

#[derive(Debug)]
pub(crate) struct Asset {
    pub(crate) destination: &'static str,
    pub(crate) content: &'static str,
}

#[derive(Debug)]
pub(crate) struct SyncedDirectory {
    pub(crate) source: &'static str,
    pub(crate) destination: &'static str,
}

/// Where a provider reads its hook registration from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HookRegistration {
    /// The hooks are a section of the provider's settings file.
    InSettings(&'static str),
    /// The hooks are a file of their own.
    File(&'static str),
}

impl HookRegistration {
    pub(crate) fn path(self) -> &'static str {
        match self {
            Self::InSettings(path) | Self::File(path) => path,
        }
    }
}

/// Fixed files the hook runtime needs inside the provider, embedded in the binary.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bridge {
    /// Directory published as a whole; assets outside one are published individually.
    pub(crate) directory: Option<&'static str>,
    pub(crate) assets: &'static [Asset],
}

/// How a provider's section of the shared hook config is shaped and merged with external bundles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HookFormat {
    /// The section is the bare event map; a bundle keeps its events under `hooks` in the settings
    /// file.
    SettingsSection,
    /// The section is `{"hooks": events}`; a bundle file also keeps its events under `hooks`.
    WrappedEvents,
    /// The section is `{"hooks": events}`; a bundle file is the event map itself.
    BareEvents,
    /// The section is a map from hook name to its event map, and a bundle file is such a map
    /// too, so a bundle's hooks merge in under their own names.
    NamedSpecs,
}

impl HookFormat {
    /// Key under which the bundle's events merge into the generated section; `None` when the
    /// section is the event map itself.
    pub(crate) fn merge_target_key(self) -> Option<&'static str> {
        match self {
            Self::SettingsSection | Self::NamedSpecs => None,
            Self::WrappedEvents | Self::BareEvents => Some("hooks"),
        }
    }

    /// Key under which a bundle's hook file keeps its events; `None` when the file is the
    /// event map itself.
    pub(crate) fn bundle_events_key(self) -> Option<&'static str> {
        match self {
            Self::SettingsSection | Self::WrappedEvents => Some("hooks"),
            Self::BareEvents | Self::NamedSpecs => None,
        }
    }
}

/// Whether the shared hook config must contain a section for the provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HookSection {
    Required,
    Optional,
}

/// What an external hook bundle captures from the provider's home besides the hook file.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BundleCapture {
    /// A config file captured as it is.
    pub(crate) config_file: Option<&'static str>,
    /// A directory whose shell scripts that sit directly in it are captured.
    pub(crate) top_level_scripts_dir: Option<&'static str>,
}

impl BundleCapture {
    pub(crate) const NOTHING: Self = Self {
        config_file: None,
        top_level_scripts_dir: None,
    };
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct HookSpec {
    /// Directory of the source tree that holds the hook scripts.
    pub(crate) source: &'static str,
    pub(crate) scripts_dir: &'static str,
    pub(crate) registration: HookRegistration,
    pub(crate) format: HookFormat,
    pub(crate) section: HookSection,
    /// File an external hook bundle writes its registration to.
    pub(crate) external_file: &'static str,
    pub(crate) bundle: BundleCapture,
    pub(crate) bridge: Bridge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SkillSource {
    /// Rendered from the source skills with their frontmatter.
    RenderFrontmatter,
    /// Rendered with frontmatter plus a per-skill invocation policy file.
    RenderWithInvocationPolicy,
    /// Copied from the skills another provider rendered, which that provider must render first.
    CopyRendered(ProviderId),
}

#[derive(Debug)]
pub(crate) struct SkillSpec {
    pub(crate) destination: &'static str,
    pub(crate) source: SkillSource,
}

/// How a provider enforces the command rules, for providers that do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CommandRuleSpec {
    /// Rules are a `permissions` block inside the hook registration.
    InHookRegistration,
    /// Rules are files inside the hooks directory.
    RuleFiles {
        permissions: &'static str,
        /// Files the hooks directory takes from the source and verification requires.
        source_files: &'static [&'static str],
    },
    /// Rules are one execpolicy file published on its own.
    ExecpolicyFile { rules_file: &'static str },
}

impl CommandRuleSpec {
    /// The rules file published individually.
    pub(crate) fn published_file(self) -> Option<&'static str> {
        match self {
            Self::ExecpolicyFile { rules_file } => Some(rules_file),
            Self::InHookRegistration | Self::RuleFiles { .. } => None,
        }
    }

    /// Files rendered inside the hooks directory after it is synced.
    pub(crate) fn generated_files(self) -> Vec<&'static str> {
        match self {
            Self::RuleFiles { permissions, .. } => vec![permissions],
            Self::InHookRegistration | Self::ExecpolicyFile { .. } => Vec::new(),
        }
    }

    pub(crate) fn source_files(self) -> &'static [&'static str] {
        match self {
            Self::RuleFiles { source_files, .. } => source_files,
            Self::InHookRegistration | Self::ExecpolicyFile { .. } => &[],
        }
    }
}

/// Where the rendered config the sync reads lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConfigLocation {
    /// The provider keeps its hook registration and config in one file.
    SameAsHookRegistration,
    File(&'static str),
    /// The config is a directory published as a whole.
    BundleDirectory(&'static str),
}

/// How the rendered config file of a provider is produced at render time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RenderedConfig {
    /// Rendered together with the hook registration or the bridge bundle, so there is nothing
    /// more to write.
    WithHooks,
    /// A fixed document, written as it is.
    Fixed(&'static str),
    /// The source file at this path, applied to the installed config; a missing file adds nothing.
    SourceFile(&'static str),
    /// The source's TOML config with the guarded filesystem entries of the secret path policy and
    /// the external hook features merged in, applied to the installed config.
    SourceTomlWithGuardedFilesystem,
    /// The source JSON file at this path with the generated tool `permissions` merged in, applied to the installed config; a missing file adds nothing.
    SourceJsonWithToolPermissions(&'static str),
    /// The source's MCP servers where the provider's [`McpSpec`] puts them in this file, applied
    /// to the installed file.
    McpServers,
}

impl RenderedConfig {
    /// Whether rendering applies the generated config to the installed one, so the installed
    /// config must be carried into the output first.
    pub(crate) fn merges_into_installed(self) -> bool {
        matches!(
            self,
            Self::SourceFile(_)
                | Self::SourceTomlWithGuardedFilesystem
                | Self::SourceJsonWithToolPermissions(_)
                | Self::McpServers
        )
    }
}

/// The provider's mutable config and how installation syncs the rendered one into it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConfigSpec {
    pub(crate) location: ConfigLocation,
    pub(crate) rendered: RenderedConfig,
    pub(crate) sync: ConfigSync,
    /// Source directories the config refers to, such as Claude's statusline command.
    pub(crate) directories: &'static [SyncedDirectory],
}

/// How a provider reads the MCP servers the source declares, shaped like [`HookSpec`]: where they
/// are registered, and the form a remote server takes there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct McpSpec {
    pub(crate) registration: McpRegistration,
    pub(crate) entry: McpEntry,
}

/// Where a provider reads its MCP servers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum McpRegistration {
    /// The mapping at `servers` inside the provider's config. Its sync tracks the servers so ones
    /// the user added stay, and leaves the mapping out of every [`Ownership::Keys`] claim.
    InConfig { servers: &'static [&'static str] },
    /// The mapping at `servers` of a JSON file of its own at `path`, which the provider's CLI also
    /// writes, synced like a second config ([`ConfigSpec::mcp_server_file`]).
    File {
        path: &'static str,
        servers: &'static [&'static str],
    },
    /// A plugin of its own in this directory of the skills destination, which the provider loads
    /// in place and never writes to, so no sync races the provider for it.
    SkillsDirectoryPlugin { directory: &'static str },
}

impl McpRegistration {
    /// The path of the file of its own, when the provider has one.
    fn own_file(self) -> Option<&'static str> {
        match self {
            Self::File { path, .. } => Some(path),
            Self::InConfig { .. } | Self::SkillsDirectoryPlugin { .. } => None,
        }
    }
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

/// One synced file of a provider: which one, how it is synced, and its path.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProviderFile {
    pub(crate) file: SyncedFile,
    pub(crate) config: ConfigSpec,
    pub(crate) path: &'static str,
    /// Where the file holds the MCP servers, from the provider's [`McpSpec`].
    pub(crate) mcp: Option<McpMapping>,
}

impl ProviderFile {
    /// The key path of the MCP servers the file holds.
    pub(crate) fn mcp_servers(self) -> Option<&'static [&'static str]> {
        self.mcp.map(|mapping| mapping.path)
    }

    /// The sidecar next to the file, when its sync tracks keys.
    pub(crate) fn sidecar(self) -> Option<&'static str> {
        self.config.sidecar_file(self.mcp.is_some())
    }
}

/// Which of a provider's synced files a sync updates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SyncedFile {
    /// The provider's config.
    Config,
    /// The provider's own MCP server file.
    McpServers,
}

#[derive(Clone, Debug)]
pub(crate) struct ProviderSpec {
    pub(crate) id: ProviderId,
    pub(crate) key: &'static str,
    pub(crate) display_name: &'static str,
    pub(crate) home_dir: &'static str,
    pub(crate) hook: HookSpec,
    pub(crate) skill: Option<&'static SkillSpec>,
    pub(crate) instructions: Option<&'static str>,
    pub(crate) command_rule: Option<CommandRuleSpec>,
    pub(crate) config: Option<ConfigSpec>,
    /// Where the provider reads the MCP servers; `None` when the harness renders it none.
    pub(crate) mcp: Option<McpSpec>,
    /// Files an earlier release installed and that installation now removes.
    pub(crate) retired_files: &'static [&'static str],
}

impl ConfigSpec {
    /// The sidecar next to the config, when its sync tracks keys or the config holds MCP servers.
    pub(crate) fn sidecar_file(&self, holds_mcp_servers: bool) -> Option<&'static str> {
        self.sync.sidecar_file(holds_mcp_servers)
    }

    /// A provider's own MCP server file: it claims nothing, so every key stays the user's but the
    /// servers, which the sync tracks.
    pub(crate) const fn mcp_server_file(path: &'static str) -> Self {
        Self {
            location: ConfigLocation::File(path),
            rendered: RenderedConfig::McpServers,
            sync: ConfigSync {
                format: ConfigFormat::Json,
                ownership: &[],
                when_missing: WhenMissing::Create,
                home_command_lists: &[],
                home_rule_lists: &[],
            },
            directories: &[],
        }
    }
}

impl ProviderSpec {
    /// The rules file published individually.
    pub(crate) fn published_rule_file(&self) -> Option<&'static str> {
        self.command_rule.and_then(CommandRuleSpec::published_file)
    }

    /// Rule files rendered inside the hooks directory after it is synced.
    pub(crate) fn generated_rule_files(&self) -> Vec<&'static str> {
        self.command_rule
            .map_or_else(Vec::new, CommandRuleSpec::generated_files)
    }

    /// Rule files that the hooks directory takes from the source.
    pub(crate) fn source_rule_files(&self) -> &'static [&'static str] {
        self.command_rule.map_or(&[], CommandRuleSpec::source_files)
    }

    /// Source directories the provider's config refers to.
    pub(crate) fn config_directories(&self) -> &'static [SyncedDirectory] {
        self.config.map_or(&[], |config| config.directories)
    }

    /// The rendered config file published on its own, when it is not the hook registration
    /// and not a bundle directory.
    pub(crate) fn config_file(&self) -> Option<&'static str> {
        match self.config?.location {
            ConfigLocation::File(path) => Some(path),
            ConfigLocation::SameAsHookRegistration | ConfigLocation::BundleDirectory(_) => None,
        }
    }

    /// The provider's own MCP server file with its path, when it has one.
    pub(crate) fn mcp_file(&self) -> Option<(ConfigSpec, &'static str)> {
        let path = self.mcp?.registration.own_file()?;
        Some((ConfigSpec::mcp_server_file(path), path))
    }

    /// Where the synced file `file` holds the MCP servers, and the form of each, when it does.
    pub(crate) fn mcp_servers_in(&self, file: SyncedFile) -> Option<McpMapping> {
        let mcp = self.mcp?;
        let path = match (mcp.registration, file) {
            (McpRegistration::InConfig { servers }, SyncedFile::Config)
            | (McpRegistration::File { servers, .. }, SyncedFile::McpServers) => servers,
            (McpRegistration::InConfig { .. }, SyncedFile::McpServers)
            | (McpRegistration::File { .. }, SyncedFile::Config)
            | (McpRegistration::SkillsDirectoryPlugin { .. }, _) => return None,
        };
        Some(McpMapping {
            path,
            entry: mcp.entry,
        })
    }

    /// The synced file `file` names, when the provider has it.
    pub(crate) fn synced(&self, file: SyncedFile) -> Option<ProviderFile> {
        self.synced_files().find(|synced| synced.file == file)
    }

    /// Every synced file of the provider, with its path.
    pub(crate) fn synced_files(&self) -> impl Iterator<Item = ProviderFile> {
        let config = self
            .config
            .zip(self.config_path())
            .map(|(config, path)| ProviderFile {
                file: SyncedFile::Config,
                config,
                path,
                mcp: self.mcp_servers_in(SyncedFile::Config),
            });
        let mcp = self.mcp_file().map(|(config, path)| ProviderFile {
            file: SyncedFile::McpServers,
            config,
            path,
            mcp: self.mcp_servers_in(SyncedFile::McpServers),
        });
        config.into_iter().chain(mcp)
    }

    /// The path of the rendered config, whichever role the file or directory also plays.
    pub(crate) fn config_path(&self) -> Option<&'static str> {
        match self.config?.location {
            ConfigLocation::SameAsHookRegistration => Some(self.hook.registration.path()),
            ConfigLocation::File(path) | ConfigLocation::BundleDirectory(path) => Some(path),
        }
    }
}

pub(crate) use super::registry::PROVIDERS;
