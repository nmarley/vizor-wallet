# Plan: Separate Android testnet app identity

Android currently has one `applicationId`, `com.keplr.vizor`. Desktop already
ships a distinct testnet app (`com.keplr.vizor.testnet`, "Vizor Testnet").
`fvm flutter run` with `ZCASH_DEFAULT_NETWORK=test` therefore installs over
Play Vizor. A debug version-code downgrade makes Flutter uninstall the store
app and wipe local wallet state.

Drive Android `applicationId` and launcher name from the existing
`ZCASH_DEFAULT_NETWORK` dart-define, the same one-knob pattern as the deeplink
host. Do not add Gradle product flavors. A second `--flavor` knob can disagree
with the network define, and it would break every current `flutter run`, Play,
and F-Droid path.

Also suffix debug builds with `.debug` so a default `flutter run` cannot
uninstall Play Vizor again.

Local only. Do not add a Play or GitHub Android testnet APK.

Stage 1: Gradle identity from `ZCASH_DEFAULT_NETWORK`
  1a: `main` -> `com.keplr.vizor` / "Vizor"; `test` -> `com.keplr.vizor.testnet` / "Vizor Testnet"; `regtest` -> `com.keplr.vizor.regtest` / "Vizor Regtest"
  1b: Keep Kotlin `namespace` as `com.keplr.vizor`
  1c: Debug `applicationIdSuffix` `.debug`
  1d: Manifest label via placeholder; leave Play/F-Droid on default mainnet

Stage 2: Distinct launcher icon for testnet (and regtest)

Stage 3: Docs and deep-link guard
  3a: Document the Android testnet run command in `AGENTS.md` and `CONTRIBUTING.md`
  3b: Do not `autoVerify` production `link.vizor.cash` from non-mainnet packages
