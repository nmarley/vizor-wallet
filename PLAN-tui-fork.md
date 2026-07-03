# PLAN: Vizor TUI Fork

A terminal-first Zcash wallet for Linux (primary) and macOS, built as a
Rust binary that shares the existing librustzcash-backed wallet core with
the Flutter app. No Dart, no Flutter, no OS keyring.

## Goals

- Reuse the existing Rust wallet core (TX, shielding, sync, PCZT) verbatim.
- Never roll our own logic or encryption. All crypto stays in the vetted
  crates already in `rust/Cargo.toml` (`zcash_client_backend`,
  `zcash_client_sqlite`, `orchard`, `sapling-crypto`, `pczt`) and the
  existing `secret_payload.rs` (PBKDF2-HMAC-SHA256 + AES-256-GCM).
- Eliminate the Linux "unlock your keyring" failure mode. Lock and unlock
  the wallet in-app with a password-derived key over an encrypted file. No
  libsecret, no SecretService, no D-Bus, no OS Keychain dependency.
- Target Linux and macOS on both `x86_64` and `aarch64`. Never Windows.
- Fewer screens than the mobile app. A single active account, no avatars,
  no decorative chrome.

## Non-Goals (Milestone 1)

- Keystone hardware wallet (needs animated-QR in a terminal; deferred).
- Shielding UI, multi-account switching, voting, and swap (logic may exist
  in core but is not surfaced in the first TUI milestone).
- Windows support, ever.

## Architecture Decisions

- **Shared core crate in a Cargo workspace.** `rust/` becomes a workspace.
  The FRB-free wallet logic moves into a new `wallet-core` lib crate. Both
  the existing Flutter FRB layer and the new TUI binary depend on it. This
  avoids duplicating ~10k lines and keeps one source of truth.
- **Sync progress via a Rust channel, not `StreamSink`.** The only real
  coupling to `flutter_rust_bridge` in the `api/` layer is `StreamSink` for
  sync and mempool progress. The TUI consumes progress from a `wallet-core`
  channel (mpsc/watch) inside its tokio loop. `run_full_sync_blocking`
  already proves a StreamSink-free sync path works.
- **At-rest encryption is a password-derived key over an encrypted file.**
  Reuse `secret_payload.rs` unchanged. The encrypted seed/mnemonic blob and
  a password verifier live in a plain file under the platform data dir
  (`$XDG_DATA_HOME/vizor-tui/` on Linux, `~/Library/Application Support/`
  on macOS). Lock/unlock is entirely in-app.
- **Feature-gate optional subsystems out of the lean TUI build.** `voting`,
  `keystone`, and `transparent_receive_cache` are gated off for Milestone 1
  so the TUI binary stays small.
- **TUI stack:** `ratatui` + `crossterm` for rendering/input, `tokio` (already
  a dependency) for the async event loop and sync.

## Stages

Stage 1: Establish workspace and extract shared core
  1a: Convert `rust/` into a Cargo workspace; add a `.gitignore` audit for
      the new crate's `target/` before any build
  1b: Move FRB-free logic (`wallet/`, `network`, `secret_payload`,
      `keys`, `sync_engine`) into a new `wallet-core` lib crate
  1c: Keep `flutter_rust_bridge`, `ffi.rs`, `frb_generated.rs`, and the
      `StreamSink`-bearing `api/` shims in the existing lib crate, now
      depending on `wallet-core`
  1d: Replace the `StreamSink` sync/mempool coupling with a `wallet-core`
      channel abstraction; the FRB layer adapts the channel to `StreamSink`
  1e: Verify the Flutter app still builds and `cargo test` passes unchanged

Stage 2: Rust-native secret store (remove the keyring dependency)
  2a: Add `FileSecretStore` in `wallet-core` writing an AES-GCM blob to the
      platform data dir, mirroring the Dart `AppSecureStore` key layout
  2b: In-app lock/unlock: password verifier plus per-account encrypted
      mnemonic, all via existing `secret_payload`
  2c: Unit tests for round-trip, wrong password, and missing file

Stage 3: TUI binary skeleton
  3a: New `vizor-tui` bin crate (ratatui + crossterm + tokio); config for
      lightwalletd endpoint, network, and data dir
  3b: App state machine and screen router; sync progress consumed from the
      `wallet-core` channel
  3c: Non-interactive smoke test harness that drives the state machine
      without a real TTY

Stage 4: Read-only screens
  4a: Unlock screen (decrypt the local blob)
  4b: Home (balance, sync status bar, recent transactions)
  4c: Receive (unified and transparent address, in-terminal QR)
  4d: Transactions (history list plus detail view)

Stage 5: Write flows
  5a: Onboarding (create then show mnemonic; import then enter mnemonic;
      set password; birthday height)
  5b: Send (address validation, integer-only amount parse, fee estimate,
      confirm, execute proposal, broadcast)
  5c: Settings (change endpoint, lock now, delete/reset)

Stage 6: Packaging
  6a: Build binaries for `x86_64` and `aarch64` on linux-gnu and macOS
  6b: Release build documentation, no installer

## Screen Set

1. Unlock: password prompt, in-app decrypt of the local blob
2. Onboarding: create or import, set password, birthday height
3. Home: balance, sync status bar, recent transactions, single active account
4. Receive: unified address and transparent address, in-terminal QR
5. Send: address, amount, fee estimate, confirm
6. Transactions: full history and a detail view
7. Settings: lightwalletd endpoint, lock now, delete/reset

## Open Questions To Resolve During Stage 1

- Exact `wallet-core` boundary: which `api/wallet.rs` and `api/sync.rs`
  functions carry real logic versus pure FRB glue.
- Progress-event shape for the channel that replaces `StreamSink`, derived
  from how `sync_engine` currently produces events.
- Whether the file store should be byte-compatible with the Dart
  `AppSecureStore` key and salt layout for potential cross-use.
