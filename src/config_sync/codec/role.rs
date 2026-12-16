/// Which side of a sync a document is parsed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// The rendered config, which must say something.
    Generated,
    /// The user's config, where an empty YAML file is an empty mapping.
    Installed,
}
