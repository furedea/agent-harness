mod cli;
mod config_sync;
mod file_op;
mod generation;
mod install_plan;
mod inventory;
mod layout;
mod manifest;
mod profile;
mod provider;
mod render;
mod runtime;
mod runtime_root;
mod shell;
mod source;
mod source_model;

pub use cli::run;

#[cfg(test)]
pub(crate) fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "{prefix}-{}-{nanos}-{sequence}",
        std::process::id()
    ))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::unique_temp_dir;

    #[test]
    fn unique_temp_dir_returns_distinct_paths_on_consecutive_calls() {
        let paths: HashSet<_> = (0..1024).map(|_| unique_temp_dir("test")).collect();
        assert_eq!(paths.len(), 1024);
    }
}
