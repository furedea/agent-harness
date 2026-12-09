{
  agentHarnessModule,
  home-manager,
  pkgs,
  source,
}:
let
  inherit (pkgs) lib;

  configuration = home-manager.lib.homeManagerConfiguration {
    inherit pkgs;
    modules = [
      agentHarnessModule
      {
        home = {
          homeDirectory = "/Users/test";
          stateVersion = "25.11";
          username = "test";
        };
        programs.agent-harness = {
          enable = true;
          inherit source;
          devin.enable = false;
          hermes.enable = false;
        };
      }
    ];
  };
  inherit (configuration.config.programs.agent-harness) enabledProviders;
in
# `agent-harness verify --provider` takes these ids, so a disabled provider's files are not required.
assert lib.assertMsg (
  lib.sort lib.lessThan enabledProviders == [
    "antigravity"
    "claude"
    "codex"
    "dsh"
    "pi"
  ]
) "enabledProviders should list exactly the enabled providers, got ${toString enabledProviders}";
pkgs.writeText "home-manager-enabled-providers-check" (builtins.toJSON enabledProviders)
