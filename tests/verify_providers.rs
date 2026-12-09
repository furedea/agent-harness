#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "integration tests build fixtures on disk and fail fast on any error"
)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The providers a Home Manager installation that disables Devin and Hermes links into the home.
const ENABLED: [&str; 5] = ["claude", "codex", "antigravity", "pi", "dsh"];

#[test]
fn verify_ignores_the_files_of_providers_it_is_not_asked_to_check() {
    let fixture = Fixture::without_devin_and_hermes("unselected");

    let output = fixture.verify(&ENABLED);

    assert!(output.status.success(), "{}", stderr(&output));
}

#[test]
fn verify_checks_every_provider_when_none_is_selected() {
    let fixture = Fixture::without_devin_and_hermes("all");

    let output = fixture.verify(&[]);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(".config/devin/"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn verify_rejects_a_missing_file_of_a_selected_provider() {
    let fixture = Fixture::without_devin_and_hermes("selected");
    std::fs::remove_file(fixture.prefix().join(".dsh/hooks.json")).unwrap();

    let output = fixture.verify(&ENABLED);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(".dsh/hooks.json"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn verify_rejects_a_selected_provider_that_is_not_installed() {
    let fixture = Fixture::without_devin_and_hermes("devin");

    let output = fixture.verify(&["claude", "devin"]);

    assert!(!output.status.success());
    assert!(
        stderr(&output).contains(".config/devin/"),
        "{}",
        stderr(&output)
    );
}

/// A prefix installed from the complete source, then stripped of what Home Manager leaves out of
/// the home for disabled providers, with the source's runtime command on `PATH`.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn without_devin_and_hermes(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "agent-harness-verify-providers-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let fixture = Self { root };
        fixture.install();
        remove_disabled_providers(&fixture.prefix());
        write_runtime_command(&fixture.root.join("bin"));
        fixture
    }

    fn prefix(&self) -> PathBuf {
        self.root.join("home")
    }

    fn verify(&self, providers: &[&str]) -> Output {
        let mut command = harness();
        command
            .env("PATH", self.root.join("bin"))
            .arg("verify")
            .arg("--source")
            .arg(complete_source())
            .arg("--prefix")
            .arg(self.prefix())
            .args(
                providers
                    .iter()
                    .flat_map(|provider| ["--provider", provider]),
            );
        command.output().unwrap()
    }

    fn install(&self) {
        let output = harness()
            .arg("install")
            .arg("--source")
            .arg(complete_source())
            .arg("--prefix")
            .arg(self.prefix())
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Home Manager links nothing of a disabled provider into the home and syncs none of its configs.
fn remove_disabled_providers(prefix: &Path) {
    for directory in [".config/devin", ".devin", ".hermes"] {
        std::fs::remove_dir_all(prefix.join(directory)).unwrap();
    }
}

fn write_runtime_command(bin: &Path) {
    use std::os::unix::fs::PermissionsExt;

    std::fs::create_dir_all(bin).unwrap();
    let command = bin.join("fixture-runtime");
    std::fs::write(&command, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(command, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn harness() -> Command {
    Command::new(env!("CARGO_BIN_EXE_agent-harness"))
}

fn complete_source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/complete-source")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
