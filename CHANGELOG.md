# Changelog

## [0.10.5](https://github.com/furedea/agent-harness/compare/agent-harness-v0.10.4...agent-harness-v0.10.5) (2026-12-23)


### Bug Fixes

* **deps:** update rust crate toml_edit to v0.25.22 ([#298](https://github.com/furedea/agent-harness/issues/298)) ([775eff3](https://github.com/furedea/agent-harness/commit/775eff3d726fd8b111bb510d12cbbf8a28041e7a))

## [0.10.4](https://github.com/furedea/agent-harness/compare/agent-harness-v0.10.3...agent-harness-v0.10.4) (2026-12-16)


### Bug Fixes

* **tests:** make test temp directory names unique ([#286](https://github.com/furedea/agent-harness/issues/286)) ([aa6e869](https://github.com/furedea/agent-harness/commit/aa6e8695a5e2610bd2147954139d492bbdeec90e))

## [0.10.3](https://github.com/furedea/agent-harness/compare/agent-harness-v0.10.2...agent-harness-v0.10.3) (2026-12-09)


### Features

* **verify:** check only the providers an installation enables ([#278](https://github.com/furedea/agent-harness/issues/278)) ([f3151da](https://github.com/furedea/agent-harness/commit/f3151da6a2446015d35bdc95d0d95f700d2357f7))


### Bug Fixes

* **deps:** update yanked serde crates to 1.0.230 ([#279](https://github.com/furedea/agent-harness/issues/279)) ([17b77c5](https://github.com/furedea/agent-harness/commit/17b77c5aaa74eb79b1f67914894f7967cad8817f))

## [0.10.2](https://github.com/furedea/agent-harness/compare/agent-harness-v0.10.1...agent-harness-v0.10.2) (2026-12-07)


### Bug Fixes

* **deps:** update rust crate anyhow to v1.0.105 ([#275](https://github.com/furedea/agent-harness/issues/275)) ([ed66452](https://github.com/furedea/agent-harness/commit/ed66452a56e232238fd654ba115bdb9bc3bfeafc))
* **deps:** update serde_json to address advisory ([#277](https://github.com/furedea/agent-harness/issues/277)) ([b7c4ee0](https://github.com/furedea/agent-harness/commit/b7c4ee0b74b643772856bb7eda69362a1bf03a73))


### Performance Improvements

* **ci:** consolidate static checks and bump reusable-workflows to v2.0.0 ([#272](https://github.com/furedea/agent-harness/issues/272)) ([97ce69b](https://github.com/furedea/agent-harness/commit/97ce69b81b1b5b3407d59436db72ca132ea708d6))

## [0.10.1](https://github.com/furedea/agent-harness/compare/agent-harness-v0.10.0...agent-harness-v0.10.1) (2026-12-01)


### Bug Fixes

* treat an empty installed JSON file as blank ([#270](https://github.com/furedea/agent-harness/issues/270)) ([b16c370](https://github.com/furedea/agent-harness/commit/b16c37023e805f54d9f54bd9068cf9637ded56a8))

## [0.10.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.16...agent-harness-v0.10.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* remove the generated protection of installed files ([#265](https://github.com/furedea/agent-harness/issues/265))
* remove the agent GitHub token ([#264](https://github.com/furedea/agent-harness/issues/264))
* **pi:** remove the srt sandbox extension ([#263](https://github.com/furedea/agent-harness/issues/263))

### Features

* render MCP servers declared once in the source ([#268](https://github.com/furedea/agent-harness/issues/268)) ([2eb9fe7](https://github.com/furedea/agent-harness/commit/2eb9fe728b0d453e21cd313e9f19539dcf98bf48))


### Code Refactoring

* **pi:** remove the srt sandbox extension ([#263](https://github.com/furedea/agent-harness/issues/263)) ([d1f8a11](https://github.com/furedea/agent-harness/commit/d1f8a1162b7edccd43f53516ed5374474c45d82d))
* remove the agent GitHub token ([#264](https://github.com/furedea/agent-harness/issues/264)) ([ea5741d](https://github.com/furedea/agent-harness/commit/ea5741d3cc7a932df9b719cc3b9bf557feafb89f))
* remove the generated protection of installed files ([#265](https://github.com/furedea/agent-harness/issues/265)) ([2008c43](https://github.com/furedea/agent-harness/commit/2008c43b46047b8b8b3a37de4a7df1626cd1d9ce))

## [0.9.16](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.15...agent-harness-v0.9.16) (2026-11-25)


### Bug Fixes

* **deps:** update rust crate clap to v4.6.10 ([#258](https://github.com/furedea/agent-harness/issues/258)) ([5e5f0e2](https://github.com/furedea/agent-harness/commit/5e5f0e2f224e0fee9edc322b7c2dc1df95140bec))
* **deps:** update rust crate toml_edit to v0.25.21 ([#259](https://github.com/furedea/agent-harness/issues/259)) ([9b27298](https://github.com/furedea/agent-harness/commit/9b27298c65ef6ce58c03ab18a2a7b78d064a2a7c))

## [0.9.15](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.14...agent-harness-v0.9.15) (2026-11-21)


### Features

* **adr:** adopt the shared ADR checks ([#254](https://github.com/furedea/agent-harness/issues/254)) ([94125a0](https://github.com/furedea/agent-harness/commit/94125a095a7608253cd5977d3cbb000512bf7a8c))
* **antigravity:** add the Antigravity provider ([#257](https://github.com/furedea/agent-harness/issues/257)) ([1727a70](https://github.com/furedea/agent-harness/commit/1727a70c055f4f290e32827b6b59f21dab299f0c))

## [0.9.14](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.13...agent-harness-v0.9.14) (2026-11-13)


### Bug Fixes

* **codex:** handle edge cases in guarded path matching ([#240](https://github.com/furedea/agent-harness/issues/240)) ([25105ec](https://github.com/furedea/agent-harness/commit/25105eca2164f0ab52ae6b8831ca1840b7184f29))
* **codex:** match UNC project roots against workspace entries ([#244](https://github.com/furedea/agent-harness/issues/244)) ([a24332b](https://github.com/furedea/agent-harness/commit/a24332bb6cd3a816ceac6607b68c319a6084054e))
* **pi:** anchor secret paths at the repo root and reject ambiguous patterns ([#245](https://github.com/furedea/agent-harness/issues/245)) ([58ceb35](https://github.com/furedea/agent-harness/commit/58ceb356a028a252de56e39608654b84d3426ec4))
* **pi:** keep git common dir whitespace and name the hook write operation ([#247](https://github.com/furedea/agent-harness/issues/247)) ([6c38b73](https://github.com/furedea/agent-harness/commit/6c38b734979d4f272d8c641687a8e918107d9752))

## [0.9.13](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.12...agent-harness-v0.9.13) (2026-11-12)


### Features

* **codex:** apply the secret path policy to the guarded filesystem ([#233](https://github.com/furedea/agent-harness/issues/233)) ([0830fd9](https://github.com/furedea/agent-harness/commit/0830fd91242c7be251ffbde7f8e0350788df96b1))
* **pi:** run Pi shell and file tools inside srt ([#228](https://github.com/furedea/agent-harness/issues/228)) ([37de3ac](https://github.com/furedea/agent-harness/commit/37de3ac34cf41d26de1bcdd101a1b6c043c85545))


### Bug Fixes

* dedupe the Nix socket in Pi's srt policy and name the failed sidecar write ([#237](https://github.com/furedea/agent-harness/issues/237)) ([1ccafe0](https://github.com/furedea/agent-harness/commit/1ccafe0492afb81b920effb76d91a25d13c9e734))
* fail on missing HOME, bound GitHub API waits, reject unknown hook keys ([#218](https://github.com/furedea/agent-harness/issues/218)) ([c0b936d](https://github.com/furedea/agent-harness/commit/c0b936d71d287f700ec931f2c2d69b54c4534338))
* **install:** publish atomically and keep Claude settings keys the harness does not own ([#219](https://github.com/furedea/agent-harness/issues/219)) ([c914c76](https://github.com/furedea/agent-harness/commit/c914c7645e294b8836aa0a2e8d1fcc1d6a52549a))
* **pi:** confirm ask decisions and deliver skills, instructions, and settings ([#223](https://github.com/furedea/agent-harness/issues/223)) ([2e755af](https://github.com/furedea/agent-harness/commit/2e755aff63eda2ff3460a117005ea871ff22ee29))

## [0.9.12](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.11...agent-harness-v0.9.12) (2026-11-11)


### Bug Fixes

* **generation:** keep the source sandbox denyWrite entries when rendering Claude settings ([#214](https://github.com/furedea/agent-harness/issues/214)) ([7c415fd](https://github.com/furedea/agent-harness/commit/7c415fd2ddafff2086ed11ca7763e96672dc33fa))

## [0.9.11](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.10...agent-harness-v0.9.11) (2026-11-09)


### Bug Fixes

* **generation:** keep exceptions and programs in generate-forbidden-commands ([#204](https://github.com/furedea/agent-harness/issues/204)) ([48c44db](https://github.com/furedea/agent-harness/commit/48c44dbdf5827869774bf704f9786a10ec6b9890))

## [0.9.10](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.9...agent-harness-v0.9.10) (2026-11-09)


### Features

* **dsh:** add DeepSeek Harness hook provider ([#188](https://github.com/furedea/agent-harness/issues/188)) ([7f0bbec](https://github.com/furedea/agent-harness/commit/7f0bbec2893f66792affe1f532b6fee310a61d9b))


### Bug Fixes

* **deps:** update rust crate toml_edit to v0.25.19 ([#197](https://github.com/furedea/agent-harness/issues/197)) ([55c500b](https://github.com/furedea/agent-harness/commit/55c500bcb1516ba7e5604c9d562655c8fe6e22de))

## [0.9.9](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.8...agent-harness-v0.9.9) (2026-10-28)


### Features

* **codex:** sync cli_auth_credentials_store into the Codex config ([#183](https://github.com/furedea/agent-harness/issues/183)) ([d70066a](https://github.com/furedea/agent-harness/commit/d70066ac75ec2bb5bb89111d8783d3ef63515322))

## [0.9.8](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.7...agent-harness-v0.9.8) (2026-10-26)


### Bug Fixes

* **codex:** sync every shell_environment_policy.set key ([#180](https://github.com/furedea/agent-harness/issues/180)) ([20bc864](https://github.com/furedea/agent-harness/commit/20bc86496583d69217168c9743916bf32e4d8369))

## [0.9.7](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.6...agent-harness-v0.9.7) (2026-10-22)


### Features

* expand ~/ in sandbox.excludedCommands when syncing Claude settings ([#175](https://github.com/furedea/agent-harness/issues/175)) ([2e90ec1](https://github.com/furedea/agent-harness/commit/2e90ec145301254fc338e441c28ac00ad331c65d))

## [0.9.6](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.5...agent-harness-v0.9.6) (2026-10-21)


### Bug Fixes

* **deps:** update rustls-webpki and webpki-roots for security advisories ([#167](https://github.com/furedea/agent-harness/issues/167)) ([70c9a22](https://github.com/furedea/agent-harness/commit/70c9a223dfbf6239f1c24fcbb2ca9948b5acfa2d))

## [0.9.5](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.4...agent-harness-v0.9.5) (2026-10-20)


### Bug Fixes

* **github-app:** refresh the agent token early and often ([#164](https://github.com/furedea/agent-harness/issues/164)) ([46a25fb](https://github.com/furedea/agent-harness/commit/46a25fb1febcad5ef060571acb29825f610eff21))

## [0.9.4](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.3...agent-harness-v0.9.4) (2026-10-18)


### Features

* give Codex shell commands the agent GitHub token ([#154](https://github.com/furedea/agent-harness/issues/154)) ([a955afe](https://github.com/furedea/agent-harness/commit/a955afe29216ce8496ea22731878303c694c807e))

## [0.9.3](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.2...agent-harness-v0.9.3) (2026-10-17)


### Features

* opt in to an agent GitHub token inside the Claude sandbox ([#149](https://github.com/furedea/agent-harness/issues/149)) ([672bcf8](https://github.com/furedea/agent-harness/commit/672bcf8869090153c7085a164a6a7bdd12991280))
* refresh the agent GitHub token from a GitHub App ([#152](https://github.com/furedea/agent-harness/issues/152)) ([79fd03c](https://github.com/furedea/agent-harness/commit/79fd03c7561bdcba50ba3c3524b9808b4eafa02d))


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.154 ([#146](https://github.com/furedea/agent-harness/issues/146)) ([6c6beb6](https://github.com/furedea/agent-harness/commit/6c6beb6205ddf9cf5b3e74f0f8f3b96f4d2d7f46))
* **deps:** update rust crate toml_edit to v0.25.17 ([#147](https://github.com/furedea/agent-harness/issues/147)) ([b57cee3](https://github.com/furedea/agent-harness/commit/b57cee369441dbdd7fbacb2ee088993bcafa8466))
* keep git push outside the Claude sandbox with the agent token ([#151](https://github.com/furedea/agent-harness/issues/151)) ([3a757e0](https://github.com/furedea/agent-harness/commit/3a757e0c44bfb16ce0dd672a5b54254ac09bbede))

## [0.9.2](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.1...agent-harness-v0.9.2) (2026-09-28)


### Bug Fixes

* **deps:** update rust crate clap to v4.6.7 ([#138](https://github.com/furedea/agent-harness/issues/138)) ([8813668](https://github.com/furedea/agent-harness/commit/8813668c41e5ffeb3df111eb4881d4e5d83ee72a))
* protect provider files and keep source Claude permission rules ([#140](https://github.com/furedea/agent-harness/issues/140)) ([9d9a8a3](https://github.com/furedea/agent-harness/commit/9d9a8a31257487aa2cd474812c13ae821cc98a63))

## [0.9.1](https://github.com/furedea/agent-harness/compare/agent-harness-v0.9.0...agent-harness-v0.9.1) (2026-09-18)


### Features

* add Devin CLI hook provider ([#131](https://github.com/furedea/agent-harness/issues/131)) ([5449a5e](https://github.com/furedea/agent-harness/commit/5449a5e1ac6fa49b4fa121edb97a74e880b747eb)), closes [#130](https://github.com/furedea/agent-harness/issues/130)
* add Hermes Agent and pi hook providers ([#134](https://github.com/furedea/agent-harness/issues/134)) ([8935eb9](https://github.com/furedea/agent-harness/commit/8935eb9de9c04f4ddb5ce8c5f68cc78e993d69b4))
* **devin:** generate command permissions into Devin config ([#136](https://github.com/furedea/agent-harness/issues/136)) ([f107690](https://github.com/furedea/agent-harness/commit/f107690771d2a754f4da083d1a00bafaae1596e0))

## [0.9.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.8.0...agent-harness-v0.9.0) (2026-09-16)


### ⚠ BREAKING CHANGES

* rename claude settings source file to settings.json ([#129](https://github.com/furedea/agent-harness/issues/129))

### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.151 ([#123](https://github.com/furedea/agent-harness/issues/123)) ([e91ec95](https://github.com/furedea/agent-harness/commit/e91ec95cc160d9cf5dd7de3f67d4776b5dcf30ad))
* **deps:** update rust crate toml_edit to v0.25.15 ([#127](https://github.com/furedea/agent-harness/issues/127)) ([9084a0c](https://github.com/furedea/agent-harness/commit/9084a0c4e6ec9eee86bc73da6737ac2a68c6a24e))
* preserve installations and validate runtime artifacts ([#126](https://github.com/furedea/agent-harness/issues/126)) ([cacb809](https://github.com/furedea/agent-harness/commit/cacb809642e16535aef44d39e46bf62c49882cb7))


### Code Refactoring

* rename claude settings source file to settings.json ([#129](https://github.com/furedea/agent-harness/issues/129)) ([05284da](https://github.com/furedea/agent-harness/commit/05284dadb0812812965eaa97bc8d79fd9efd1361))

## [0.8.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.7.1...agent-harness-v0.8.0) (2026-09-04)


### ⚠ BREAKING CHANGES

* separate personal agent source ([#116](https://github.com/furedea/agent-harness/issues/116))
* add flat composable agent profiles ([#115](https://github.com/furedea/agent-harness/issues/115))
* rename command policy to permissions ([#114](https://github.com/furedea/agent-harness/issues/114))

### Features

* add flat composable agent profiles ([#115](https://github.com/furedea/agent-harness/issues/115)) ([f591930](https://github.com/furedea/agent-harness/commit/f591930ba527115870bd441c133b15f76e26dd07))
* **cli:** add project-local runtime root ([#122](https://github.com/furedea/agent-harness/issues/122)) ([c666ab7](https://github.com/furedea/agent-harness/commit/c666ab720517dc36585d87ab10da93c6897d0577))


### Bug Fixes

* **claude:** use Edit for file permission rules ([#113](https://github.com/furedea/agent-harness/issues/113)) ([4657bd4](https://github.com/furedea/agent-harness/commit/4657bd4246447a5ce7d9b2b422304d1e8d3f4e1e))
* **deps:** update rust crate serde to v1.0.229 ([#121](https://github.com/furedea/agent-harness/issues/121)) ([7a403f4](https://github.com/furedea/agent-harness/commit/7a403f436b7dc74d488c77856cbb2706564b953e))
* **nix:** materialize mutable Claude settings ([#118](https://github.com/furedea/agent-harness/issues/118)) ([0e88474](https://github.com/furedea/agent-harness/commit/0e88474981ab204441259c631a433ad4e830d6f6))


### Code Refactoring

* rename command policy to permissions ([#114](https://github.com/furedea/agent-harness/issues/114)) ([938e9d2](https://github.com/furedea/agent-harness/commit/938e9d2a6946655ec34a2e6cc81b5ce5f4847437))
* separate personal agent source ([#116](https://github.com/furedea/agent-harness/issues/116)) ([051656c](https://github.com/furedea/agent-harness/commit/051656c18daa868f1df7377d6c25cacaeeddb09f))

## [0.7.1](https://github.com/furedea/agent-harness/compare/agent-harness-v0.7.0...agent-harness-v0.7.1) (2026-08-25)


### Bug Fixes

* **release:** use pre-major compatibility bumps ([#108](https://github.com/furedea/agent-harness/issues/108)) ([c3ad0a8](https://github.com/furedea/agent-harness/commit/c3ad0a8227ef9d4bb0192d297f796f40316184f0))

## [0.7.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.6.0...agent-harness-v0.7.0) (2026-08-24)


### ⚠ BREAKING CHANGES

* remove Herdr-specific integration ([#106](https://github.com/furedea/agent-harness/issues/106))

### Features

* support project command policies ([#101](https://github.com/furedea/agent-harness/issues/101)) ([d4f6e83](https://github.com/furedea/agent-harness/commit/d4f6e83f2d710c05a0494b4a34c57e1272ac477e))


### Bug Fixes

* keep breaking releases pre-major ([#107](https://github.com/furedea/agent-harness/issues/107)) ([428ea2f](https://github.com/furedea/agent-harness/commit/428ea2ff1ee19bc2299ae9e00e15805f3089e245))
* protect external hook assets ([#105](https://github.com/furedea/agent-harness/issues/105)) ([7de54cf](https://github.com/furedea/agent-harness/commit/7de54cfc0b3cc931d53996f5709af46a02f228f4))


### Code Refactoring

* remove Herdr-specific integration ([#106](https://github.com/furedea/agent-harness/issues/106)) ([56f0f54](https://github.com/furedea/agent-harness/commit/56f0f54ff935fdd8986553381878c3a45d2d0692))

## [0.6.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.5.0...agent-harness-v0.6.0) (2026-08-20)


### Features

* **cli:** describe top-level commands ([#95](https://github.com/furedea/agent-harness/issues/95)) ([5191269](https://github.com/furedea/agent-harness/commit/5191269971ef74e2b83c830e6266fff303a657ef))
* **cli:** list managed harness components ([#92](https://github.com/furedea/agent-harness/issues/92)) ([28e5096](https://github.com/furedea/agent-harness/commit/28e509637e3d2a6203f2ec99a3ddf7b05827784e))
* compose external hook bundles ([#100](https://github.com/furedea/agent-harness/issues/100)) ([240334a](https://github.com/furedea/agent-harness/commit/240334a210c114edba9fc8bc359b0a3ab102d55e))

## [0.5.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.4.0...agent-harness-v0.5.0) (2026-08-09)


### Features

* **skills:** add external skill sources ([#88](https://github.com/furedea/agent-harness/issues/88)) ([8445c1c](https://github.com/furedea/agent-harness/commit/8445c1cd49625999c19962580bdf7f2626ba8145))


### Bug Fixes

* **deps:** update rust crate anyhow to v1.0.104 ([#86](https://github.com/furedea/agent-harness/issues/86)) ([6f7e089](https://github.com/furedea/agent-harness/commit/6f7e089c63fdca9222741d08bb51824d5fa09646))
* **deps:** update rust crate clap to v4.6.6 ([#87](https://github.com/furedea/agent-harness/issues/87)) ([c4ea6d3](https://github.com/furedea/agent-harness/commit/c4ea6d398ad2e17482e90d9427ff44decd7b8079))
* **deps:** update rust crate toml_edit to v0.25.13 ([#79](https://github.com/furedea/agent-harness/issues/79)) ([b615094](https://github.com/furedea/agent-harness/commit/b615094168ed58821dae0d835dcf280390217b47))

## [0.4.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.3.1...agent-harness-v0.4.0) (2026-07-12)


### Features

* **herdr:** integrate upstream session hooks ([#76](https://github.com/furedea/agent-harness/issues/76)) ([b0ca5e3](https://github.com/furedea/agent-harness/commit/b0ca5e3d3d9a57550f3102371165c0ca8d3419ff))
* **skills:** add herdr skill ([#69](https://github.com/furedea/agent-harness/issues/69)) ([a497000](https://github.com/furedea/agent-harness/commit/a497000d836c08c0d0bcb0d3c6eb6c748dd6781d))


### Bug Fixes

* **deps:** update rust crate serde_json to v1.0.150 ([#66](https://github.com/furedea/agent-harness/issues/66)) ([5a0f9be](https://github.com/furedea/agent-harness/commit/5a0f9beb0e87fcdaf32911346bf53ce54e56da52))
* **hooks:** allow git commit --amend --no-edit ([#67](https://github.com/furedea/agent-harness/issues/67)) ([973b8bd](https://github.com/furedea/agent-harness/commit/973b8bd146d7fed6bfaf06a1266580bdccb11169))

## [0.3.1](https://github.com/furedea/agent-harness/compare/agent-harness-v0.3.0...agent-harness-v0.3.1) (2026-06-01)


### Bug Fixes

* **claude:** install secret path policy with hook rules ([#53](https://github.com/furedea/agent-harness/issues/53)) ([aae3efe](https://github.com/furedea/agent-harness/commit/aae3efef48e4305baec09574f8ff27c7435402e8))

## [0.3.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.2.0...agent-harness-v0.3.0) (2026-06-01)


### Features

* **install:** add release installer script ([#42](https://github.com/furedea/agent-harness/issues/42)) ([7869923](https://github.com/furedea/agent-harness/commit/78699230215437167b75ba51e6f033f3c29306d2))
* **release:** add cargo-dist packaging ([#47](https://github.com/furedea/agent-harness/issues/47)) ([917d4ed](https://github.com/furedea/agent-harness/commit/917d4ed5a611a15327cbba6690a8187985b057f8))
* **workflow:** add PR delivery policy ([#48](https://github.com/furedea/agent-harness/issues/48)) ([4c0a3c8](https://github.com/furedea/agent-harness/commit/4c0a3c8c4f24a475f2408321a7afb74ec31f02ca))
* **workflow:** add worktree branch policy ([#49](https://github.com/furedea/agent-harness/issues/49)) ([576ea6e](https://github.com/furedea/agent-harness/commit/576ea6e4af044f9718e55b2d591cd2870afb2c24))
* **workflow:** document ff-only main updates ([#50](https://github.com/furedea/agent-harness/issues/50)) ([e54410d](https://github.com/furedea/agent-harness/commit/e54410dc32143327ddbdaef0b5969091bebdb12c))


### Bug Fixes

* **deps:** pin dependencies ([#3](https://github.com/furedea/agent-harness/issues/3)) ([b36843c](https://github.com/furedea/agent-harness/commit/b36843cca169e221889df5c258701498e234e06c))

## [0.2.0](https://github.com/furedea/agent-harness/compare/agent-harness-v0.1.0...agent-harness-v0.2.0) (2026-05-28)


### Features

* add agent harness CLI ([#6](https://github.com/furedea/agent-harness/issues/6)) ([7f3c775](https://github.com/furedea/agent-harness/commit/7f3c775b09b891fc00b6cdcbacec9f051f32e1df))
* expose Nix package and Home Manager module ([#7](https://github.com/furedea/agent-harness/issues/7)) ([137a5da](https://github.com/furedea/agent-harness/commit/137a5dae2d20a1378cac8b865405065a60a4f67e))
* generate command policy files ([#14](https://github.com/furedea/agent-harness/issues/14)) ([9a3c7d0](https://github.com/furedea/agent-harness/commit/9a3c7d000801769e3da9f5d07658dee562f0fbf5))
* generate hook configurations ([#17](https://github.com/furedea/agent-harness/issues/17)) ([b5ec4d8](https://github.com/furedea/agent-harness/commit/b5ec4d8068d9f1b2b033e76051460e8fd4cc432a))
* generate protected path policy ([#18](https://github.com/furedea/agent-harness/issues/18)) ([725c04c](https://github.com/furedea/agent-harness/commit/725c04c1ad51c9b7ea1d220b1b6090a7ea6dab08))
* refine agent harness command layout ([#12](https://github.com/furedea/agent-harness/issues/12)) ([ca57421](https://github.com/furedea/agent-harness/commit/ca574217c1e521442588ecc92fc5028e1b8dca25))
* render provider skills ([#20](https://github.com/furedea/agent-harness/issues/20)) ([e7e4a21](https://github.com/furedea/agent-harness/commit/e7e4a21eae8d54d7b0b741b394b01c1823b17458))
* **skills:** add ADR operation skill ([#30](https://github.com/furedea/agent-harness/issues/30)) ([3d89283](https://github.com/furedea/agent-harness/commit/3d89283680059d50ab42ef044d42979eb0c42975))
* **skills:** add git workflow skill ([#28](https://github.com/furedea/agent-harness/issues/28)) ([9764417](https://github.com/furedea/agent-harness/commit/9764417ab059e0f76c530f998861abe5169e2780))
* standardize CLI option names ([#13](https://github.com/furedea/agent-harness/issues/13)) ([110c284](https://github.com/furedea/agent-harness/commit/110c284737f823a910ba86ad5d90c9352a7cddb9))
* synthesize provider configs ([#19](https://github.com/furedea/agent-harness/issues/19)) ([41dfb40](https://github.com/furedea/agent-harness/commit/41dfb40906a7bad6d711188f6021bce1f9074ccc))
* use file-level generated outputs ([#11](https://github.com/furedea/agent-harness/issues/11)) ([64cf683](https://github.com/furedea/agent-harness/commit/64cf683eaec64aa13f94691f115eda8464084fbd))
* use packaged source by default ([#32](https://github.com/furedea/agent-harness/issues/32)) ([6c44f34](https://github.com/furedea/agent-harness/commit/6c44f34014e8bf70fbc11082b68e2b7aa83be67f))


### Bug Fixes

* avoid git in json syntax test ([#26](https://github.com/furedea/agent-harness/issues/26)) ([d64b992](https://github.com/furedea/agent-harness/commit/d64b992c84ed3632ce7f1957b671bb5b64a98e64))
* install generated codex guarded config ([#25](https://github.com/furedea/agent-harness/issues/25)) ([1647802](https://github.com/furedea/agent-harness/commit/16478025e3a0e1133c753f7446cab0b3997981b8))
* keep user tools visible in dev shell ([#23](https://github.com/furedea/agent-harness/issues/23)) ([9a572e6](https://github.com/furedea/agent-harness/commit/9a572e613ca756d9baab05dedc60604399d52357))
* protect installed harness paths only ([#27](https://github.com/furedea/agent-harness/issues/27)) ([9911632](https://github.com/furedea/agent-harness/commit/991163203ab90adee596a444781dd508bcd6608c))
* **release:** use token for release PRs ([#38](https://github.com/furedea/agent-harness/issues/38)) ([31c010e](https://github.com/furedea/agent-harness/commit/31c010e125d13695ea1e2540e434507cf7d5b841))
* validate skill patch descriptions ([#33](https://github.com/furedea/agent-harness/issues/33)) ([519a9ad](https://github.com/furedea/agent-harness/commit/519a9ad7a21669a24fc76821ded39d3ed69eb0e8))

## Changelog
