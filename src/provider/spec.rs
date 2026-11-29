#![forbid(clippy::disallowed_methods, clippy::disallowed_types)]

pub(crate) use super::id::ProviderId;
pub(crate) use super::ownership::{
    ConfigFormat, ConfigSync, EntryMatch, KeyScope, McpEntry, McpMapping, Ownership, SIDECAR,
    WhenAbsent, WhenMissing,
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
    /// The source's MCP servers where the sync's [`ConfigSync::mcp_servers`] puts them, applied to
    /// the installed file.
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

/// Where a provider reads the MCP servers the source declares when that is outside its config.
/// Servers inside the config are declared by its sync's [`ConfigSync::mcp_servers`] instead;
/// [`ProviderSpec::mcp_destination`] tells every provider's destination from both.
#[derive(Clone, Copy, Debug)]
pub(crate) enum McpOutsideConfig {
    /// A plugin of its own in this directory of the skills destination, which the provider loads
    /// in place and never writes to, so no sync races the provider for it.
    SkillsDirectoryPlugin { directory: &'static str },
    /// A JSON file of its own at `path` that the provider's CLI also writes, synced like a second
    /// config ([`ConfigSpec::mcp_server_file`]), with remote servers in the form `entry`.
    OwnFile { path: &'static str, entry: McpEntry },
}

impl McpOutsideConfig {
    fn destination(self) -> McpDestination {
        match self {
            Self::SkillsDirectoryPlugin { directory } => McpDestination::plugin(directory),
            Self::OwnFile { path, entry } => McpDestination::OwnFile {
                config: ConfigSpec::mcp_server_file(path, entry),
                path,
            },
        }
    }
}

/// Where a provider reads the MCP servers the source declares.
#[derive(Clone, Copy, Debug)]
pub(crate) enum McpDestination {
    /// The harness renders the provider no servers.
    NotRendered,
    SkillsDirectoryPlugin {
        directory: &'static str,
    },
    /// The mapping its config's sync declares.
    Config(McpMapping),
    /// A file of its own at `path`.
    OwnFile {
        config: ConfigSpec,
        path: &'static str,
    },
}

impl McpDestination {
    const fn plugin(directory: &'static str) -> Self {
        Self::SkillsDirectoryPlugin { directory }
    }

    /// The mapping that holds the servers in a synced file, and the form of each.
    pub(crate) fn mapping(self) -> Option<McpMapping> {
        match self {
            Self::Config(mapping) => Some(mapping),
            Self::OwnFile { config, .. } => config.sync.mcp_servers,
            Self::NotRendered | Self::SkillsDirectoryPlugin { .. } => None,
        }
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
    /// MCP servers outside the provider's config; `None` when they are in the config or the
    /// provider gets none, as [`ProviderSpec::mcp_destination`] tells.
    pub(crate) mcp_outside_config: Option<McpOutsideConfig>,
    /// Files an earlier release installed and that installation now removes.
    pub(crate) retired_files: &'static [&'static str],
}

impl ConfigSpec {
    /// A provider's own MCP server file: the `mcpServers` mapping is tracked so servers the user
    /// or the provider's CLI added stay, and every other key stays the user's.
    pub(crate) const fn mcp_server_file(path: &'static str, entry: McpEntry) -> Self {
        Self {
            location: ConfigLocation::File(path),
            rendered: RenderedConfig::McpServers,
            sync: ConfigSync {
                format: ConfigFormat::Json,
                ownership: &[],
                when_missing: WhenMissing::Create,
                mcp_servers: Some(McpMapping {
                    path: &["mcpServers"],
                    entry,
                }),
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

    /// Where the provider reads the MCP servers, from wherever it is declared.
    pub(crate) fn mcp_destination(&self) -> McpDestination {
        self.mcp_outside_config
            .map(McpOutsideConfig::destination)
            .or_else(|| self.mcp_mapping().map(McpDestination::Config))
            .unwrap_or(McpDestination::NotRendered)
    }

    /// The form the provider reads a remote server in, when the harness renders it servers into a
    /// synced file.
    pub(crate) fn mcp_entry(&self) -> Option<McpEntry> {
        self.mcp_destination()
            .mapping()
            .map(|mapping| mapping.entry)
    }

    /// The provider's own MCP server file with its path, when it has one.
    pub(crate) fn mcp_file(&self) -> Option<(ConfigSpec, &'static str)> {
        match self.mcp_destination() {
            McpDestination::OwnFile { config, path } => Some((config, path)),
            McpDestination::NotRendered
            | McpDestination::SkillsDirectoryPlugin { .. }
            | McpDestination::Config(_) => None,
        }
    }

    /// The path and entry form of the MCP servers inside the provider's config, when they live
    /// there.
    pub(crate) fn mcp_mapping(&self) -> Option<McpMapping> {
        self.config?.sync.mcp_servers
    }

    /// The synced file `file` names, when the provider has it.
    pub(crate) fn synced(&self, file: SyncedFile) -> Option<ConfigSpec> {
        match file {
            SyncedFile::Config => self.config,
            SyncedFile::McpServers => self.mcp_file().map(|(config, _)| config),
        }
    }

    /// Every synced file of the provider that is published on its own, with its path.
    pub(crate) fn synced_files(&self) -> impl Iterator<Item = (ConfigSpec, &'static str)> {
        self.config
            .zip(self.config_path())
            .into_iter()
            .chain(self.mcp_file())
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
