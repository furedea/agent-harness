{
  agentHarnessModule,
  home-manager,
  pkgs,
  source,
}:
let
  inherit (pkgs) lib;

  enabledProvidersOf =
    agentHarness:
    (home-manager.lib.homeManagerConfiguration {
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
            inherit source;
          }
          // agentHarness;
        }
      ];
    }).config.programs.agent-harness.enabledProviders;

  withoutDevinAndHermes = enabledProvidersOf {
    enable = true;
    devin.enable = false;
    hermes.enable = false;
  };
  moduleDisabled = enabledProvidersOf { enable = false; };
in
# `agent-harness verify --provider` takes these ids, so a disabled provider's files are not required.
assert lib.assertMsg
  (
    lib.sort lib.lessThan withoutDevinAndHermes == [
      "antigravity"
      "claude"
      "codex"
      "dsh"
      "pi"
    ]
  )
  "enabledProviders should list exactly the enabled providers, got ${toString withoutDevinAndHermes}";
assert lib.assertMsg (
  moduleDisabled == [ ]
) "a disabled module installs no provider, got ${toString moduleDisabled}";
pkgs.writeText "home-manager-enabled-providers-check" (builtins.toJSON withoutDevinAndHermes)
