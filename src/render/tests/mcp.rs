use anyhow::Result;
use serde_json::{Value, json};

use super::{install_home, test_root, write_file, write_minimal_source};

#[test]
fn install_removes_the_servers_it_wrote_before_and_keeps_the_user_ones() -> Result<()> {
    let root = test_root("install_removes_the_servers_it_wrote_before")?;
    let source = root.join("source");
    let out = root.join("out");
    write_minimal_source(&source)?;
    let devin = out.join(".config/devin");
    write_file(
        &devin.join("mcp_config.json"),
        r#"{"mcpServers": {"mine": {"command": "mine"}}}"#,
    )?;

    let servers = |names: Value| json!({ "servers": names }).to_string();
    write_file(
        &source.join("mcp_servers.json"),
        &servers(json!({"docs": {"command": "docs"}, "github": {"command": "gh"}})),
    )?;
    install_home(&source, &out)?;
    write_file(
        &source.join("mcp_servers.json"),
        &servers(json!({"github": {"command": "gh"}})),
    )?;
    install_home(&source, &out)?;

    let installed: Value = serde_json::from_str(&crate::shell::fixtures::read_to_string(
        devin.join("mcp_config.json"),
    )?)?;
    assert_eq!(
        installed,
        json!({"mcpServers": {"mine": {"command": "mine"}, "github": {"command": "gh"}}})
    );
    crate::shell::fixtures::remove_dir_all(root)?;
    Ok(())
}
