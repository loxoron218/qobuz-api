---
name: code_agent
description: Senior Rust developer using modern idiomatic Rust for `qobuz-api`
---

# qobuz-api

Unofficial Rust client library for the Qobuz music streaming API, migrated from the C# implementation by DJDoubleD.

## Core priorities

The core priorities are:

- high-performance, maintainable, idiomatic Rust code
- following modern best practices
- prefer abstractions and generics over boilerplate code
- never hardcode values that should be configurable

These priorities take precedence over preserving existing code. **Do not be afraid of refactoring or API restructuring** when it serves them; write clean, future-proof code rather than keeping an awkward interface unchanged.

## Commands

Run before committing:

```bash
cargo collate # project hygiene checks (must pass before committing)
cargo clippy --fix --allow-dirty --all-targets --all-features && cargo fmt
tidy up   # format markdown docs
cargo nextest run # all tests must pass before committing
cargo bench   # benchmarks
```

## Tech stack

- **Concurrency:** async-channel, rayon, tokio, tokio-stream
- **Data & Persistence:** base64, md-5, serde, serde_json, sqlx
- **Utilities:** criterion, notify, regex
- **Audio:** lofty
- **Network:** reqwest

## Codebase map (src/)

- `benches/` — criterion benchmarks (`hot_paths`)
- `metadata_tests/` — metadata fixture data and comparison reports
- `src/api/` — API client layer: auth (`auth/` — `proofs`), content (`content/` — `albums`, `artists`, `bundle`, `catalog`, `cover`, `discography`, `mixtape`, `persistence`, `playlists`, `stream`, `tracks`), favorites (`favorites/` — `collection`), http_client, requests (`requests/` — `dispatch`), response, retrieval, service (`service/` — `debug`), `fixture` (test-only)
- `src/api/macros.rs` — `delegate!` / `delegate_with_retry!` macros
- `src/credentials/` — `.env` I/O, `Credential` type, and web player credential extraction (`web`)
- `src/errors.rs` — typed `QobuzApiError` enum (`errors/` — `diagnostics` tests)
- `src/metadata/` — audio metadata extraction (`extractor.rs`), embedding (`embedder/` — `core`, `credits`, `dates`, `performers`), configuration (`config.rs`)
- `src/sanitize.rs` — cross-platform filename sanitization
- `src/signing.rs` — MD5-based request signature generation
- `tests/integration/` — offline stub HTTP client (`stub`) and live `live-tests` (`live/` binary: `live.rs` root with shared setup plus `login`, `browse`, `acquisition/` (`query`, `setup`), `search`, `conformance`, `verification/` (`comparison`, `exiftool`, `report`, `staging`))

## Conventions & workflow

Formatting and lints are enforced by `rustfmt.toml`, `clippy.toml`, and the `[lints.cargo]`, `[lints.clippy]`, `[lints.rust]` tables in `Cargo.toml` (notably `pedantic` and `nursery` denied).

### 1. Module & File Layout

Group modules by capability/domain. On name collisions, prefer a precise, non-vague synonym; fall back to a capability-prefixed compound (`alias_collect.rs` vs `group_collect.rs`) only when vague synonyms are all that is available.

### 2. Error Handling

Library crates use typed enums: `#[derive(Debug)]` plus a hand-written `Display`, `std::error::Error` with `source()`, and explicit `From` impls. Variants carry typed context and keep the cause; no `String`-only payloads. Add context with `map_err` (e.g. attaching a `PathBuf`); use `From` only where no extra context is needed.

Tests use `assert!` / `assert_eq!` and return `()`; a `Result`-returning test uses a concrete typed error or `Box<dyn std::error::Error>`), with no helper macros:

```rust
#[test]
fn process_item_success() {
    let service = make_service();
    assert_eq!(
        service.process(ItemId(1)),
        Some((2, PathBuf::from("/data/item_two"))),
        "next item after ItemId(1)"
    );
}
```

Rules: errors in async (Tokio) tasks must be `Send + Sync + 'static`. Binaries use a top-level error enum or `Box<dyn std::error::Error + Send + Sync + 'static>`, report the `Display` + `source()` chain on the locked stderr handle (`std::io::stderr`, handling the write `Result`).

### 3. Concurrency

Use the first abstraction that fits — never reach lower for convenience:

1. `&T` / `&mut T` via `thread::scope`: 0 alloc, 0 cycles. Default.
2. `AtomicT`, `OnceLock` / `LazyLock`: 0 alloc, ~1–10 cycles. Flags, counters, globals.
3. `RwLock` (read-heavy) / `Mutex`: 0 alloc, ~3–15 cycles.
4. `Cow<'a, T>`: 0 alloc on borrowed path. Read-heavy, rarely mutated.
5. `Box<T>`: 1 alloc. Only to transfer large `Send` values across threads.
6. `Arc<T>`: 1 alloc + ~10–30 cycles per clone/drop. Last resort for dynamic lifetimes only.

Keep lock scopes minimal and explicit — short critical sections in `{ ... }` blocks, `drop(lock)` before further work. Do not perform I/O or event dispatch while holding a lock:

```rust
{
    let mut state = shared.state.lock();
    state.current_id = Some(next_id);
    // ...
    drop(state);
}
```

Traits whose methods run on async tasks declare `Send + Sync + 'static` supertraits and return futures that are themselves `Send`:

```rust
/// Interface for all persistent storage operations.
pub trait Storage: Send + Sync + 'static {
    /// Insert a new track, returning its id.
    fn insert_track(&self, track: NewTrack) -> impl Future<Output = Result<i64>> + Send;
}
```

### 4. Documentation

Function docs require `# Arguments` and `# Returns`, but only where applicable:

```rust
//! Item processing engine.

/// Loads an item for processing.
///
/// # Arguments
///
/// * `item_path` - Path to the item file
///
/// # Returns
///
/// * `Result<Self, ParseError>` - Loaded item or parse error
pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, ParseError> { ... }
```

### 5. Testing & Benchmarking

- Use `std::env::temp_dir()` with unique per-test subdirectories for test fixtures; for technical tasks use deterministic simulation testing.
- Integration/acceptance tests live in `tests/` and carry a `//!` header referencing the originating GitHub issue / spec (e.g., `No-hardware-at-startup acceptance test (#123)`).
- Benchmarks live in `benches/` using `criterion`.
