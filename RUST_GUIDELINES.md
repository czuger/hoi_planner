# Rust guidelines

Généré par `cargo guidelines` — ne pas modifier : ce fichier est écrasé à chaque exécution.

Sources :

1. Guidelines — <https://gist.githubusercontent.com/czuger/e216e802e61c9c6d156c1a0f03b31003/raw>
2. Libraries — <https://gist.githubusercontent.com/czuger/a57c105a4fc5cf5f9920d9de99898825/raw>
3. SQLite definitions — <https://gist.githubusercontent.com/czuger/1266e6e39f19058361eaa7b274a13f00/raw>

---

# 1. Guidelines

Imports

Prefer crate::-rooted paths for imports across modules; treat this as the Rust equivalent of "absolute imports."
super:: is acceptable within tightly nested module hierarchies (e.g. a tests submodule referencing its parent, or a submodule referencing its direct parent's types).
Avoid deep super::super:: chains — restructure the module tree instead.
Avoid glob imports (use foo::*;) except for prelude modules explicitly designed for it, or in test modules (use super::*;).

Type Annotations

Annotate all pub function signatures explicitly (parameters and return type), even where inference would work.
Let type inference handle local variable bindings inside function bodies.
Prefer concrete types over generics unless genericity provides real, used value (called with more than one concrete type, or part of a public API meant to be generic).
Avoid Box<dyn Any> and other type-erasure patterns unless strictly necessary; justify with a short comment.
Avoid Box<dyn Error> for library code — prefer a concrete, well-typed error enum. Box<dyn Error> is acceptable at binary/application boundaries (e.g. main).

Docstrings

All pub items (functions, methods, structs, enums, traits) require a rustdoc comment (///), following standard rustdoc sections (# Arguments, # Returns, # Errors, # Panics as applicable).
Private (non-pub) functions get a docstring only when the logic isn't obvious from the signature and name.
Keep docstrings proportionate: short for simple functions, more detailed only when it adds real clarity.
Do not restate information already conveyed by the signature (parameter types, obvious return values).
Enforce at the crate level with #![warn(missing_docs)] (or #![deny(missing_docs)] for libraries).

Comments

Do not add comments to explain straightforward or self-evident code.
Add comments only when the logic is genuinely complex, non-obvious, or could be misread.
Keep comments short and synthetic — a brief note on intent or reasoning, not a narration of what the code does.
Avoid verbose or redundant comments; never caption the obvious.

Error Handling

Use Result<T, E> for recoverable errors and Option<T> for absence. Do not use panics as control flow.
Propagate errors with ? rather than manual match/if let chains, unless the error needs to be transformed or contextualized at that point.
Do not use unwrap() or expect() in library or production code paths. Reserve for tests, examples, and prototypes.
If used outside those contexts because a failure is provably impossible, justify with a short comment (e.g. // safe: regex is a compile-time constant).


Define proper error types (plain enums, or via thiserror) rather than stringly-typed errors (Err("something failed".to_string())) or blanket Box<dyn Error> in library code.
Do not silently discard errors with .ok(), let _ =, or similar — handle, log, or propagate explicitly.
panic! (and unreachable!, todo!, unimplemented! left in shipped code) is reserved for genuine invariant violations (bugs), not expected failure modes.

Function Size & Decomposition

Soft limit of 50 lines per function.
If a function exceeds this limit, break it into smaller, well-named sub-functions, each with a single clear responsibility and its own concise docstring.
Prefer composition of small functions over deeply nested logic or long procedural blocks.
Prefer early returns / ?-based flattening over deeply nested match/if let pyramids.

Types & Modules

One primary public type (struct, enum, or trait) per file, with its associated impl block(s).
File name (snake_case) matches the type name (e.g. struct UserAccount → user_account.rs).
Exceptions: small, tightly-coupled types may share the file with the primary type — e.g. an error enum returned by its methods, a config/builder struct feeding it, or a result type it produces.
A closely-related family of small types with no independent identity (e.g. AST node variants, a state-machine's states) may live together in one file organized around the concept they jointly express, rather than one type per file. Split it out once it grows large enough to be its own topic.
Traits implemented by multiple unrelated types get their own file; a trait implemented by only one type may be co-located with that type.

File & Module Organization

Avoid monolithic files. Split code by topic/responsibility into modules (mod foo;).
Group related modules into a directory-based module tree (subpackages) when a topic grows large enough.
Keep mod.rs / inline module-declaration files thin — pub use re-exports only, no implementation logic.
Keep lib.rs / main.rs as a thin entry point: module declarations, top-level wiring, and re-exports — no business logic.

General Principles

Favor readability and small, testable units over cleverness.
Prefer explicit over implicit in naming, typing, and structure.
Split files as soon as they start doing "too much" rather than waiting for a refactor pass.
Prefer composition over inheritance-like patterns; use traits for shared behavior, not deep hierarchies.
Align with idiomatic Rust and clippy/rustfmt defaults rather than fighting them; deviate only when this style guide explicitly says so.

Language

Code is English, whatever language the prompt is in. Identifiers, function names, comments, docstrings, commit messages and log lines are written in English even when the request or the discussion is in French.
User-facing text is French, and stays French. Error messages surfaced to users, CLI output, labels, templates — anything a reader sees is French, UTF-8, accents kept. Do not translate it, and write new user-facing text in French.

---

# 2. Libraries

# Rust dependency guidelines

These rules apply to every Rust project in this account. The goal is **one crate per job across all projects**, always at the **latest release**.

## Rules for adding or changing dependencies

1. **Use the crate listed below for each job.** Don't add a second crate that does the same job.
2. **If the job isn't listed, ask me before adding a crate.** Propose one, with a one-line reason. Don't add it silently.
3. **Add dependencies only with `cargo add`.** Never type a version number into `Cargo.toml` yourself. Your remembered versions are probably outdated; `cargo add` writes the latest release. Never use `"*"`.
4. **Turn default features off** for big crates (`reqwest`, `sqlx`, `image`, `chrono`, `eframe`, `sysinfo`, `qrcode`) with `--no-default-features`, and enable only the features the code uses.
5. **Async means tokio.** Never add async-std or smol. Never use the tokio `full` feature; list the features the code uses.
6. **TLS means rustls.** Never enable OpenSSL / `native-tls`.
7. **SQLite is always bundled** (`sqlite-bundled` for sqlx, `bundled` for rusqlite).
8. **Remove unused dependencies** when your change stops using them.
9. **Your API memory may be out of date.** Releases are newer than your training. If code doesn't compile against a crate's API, read that crate's actual source in `~/.cargo/registry/src/` or its docs.rs page before rewriting code. Don't guess.
10. **After any dependency change, run** `cargo build`, `cargo test`, `cargo clippy`, and `cargo tree -d`. `cargo tree -d` should show no duplicate versions of crates from this list.

## Existing projects that don't follow this list

- **Don't convert on your own.** When working on an existing project, keep using the crates it already has, even ones on the "Not" lists below.
- **Mention it once.** If you notice an unlisted crate or an old major version, tell me in one line at the end of your reply.
- **Don't run `cargo upgrade --incompatible` unless I ask.** Breaking upgrades are a separate task.
- **When I ask for a conversion,** follow "Converting a project" at the bottom.

---

## Crate for each job

### Web server
| Job | Crate | Features |
|---|---|---|
| HTTP server / routing | `axum` | `macros`; `multipart` for uploads |
| Cookies (signed / private) | `axum-extra` | `cookie-private`, `cookie-key-expansion` |
| Middleware (static files, headers, request logs) | `tower-http` | `fs`, `set-header`, `trace` as needed |
| Test a router without a server | `tower` (dev) | `util` |
| Read a body in tests | `http-body-util` (dev) | — |
| Raw byte buffers | `bytes` | — |
| Form / query decoding | axum's `Form<T>` / `Query<T>` | Outside axum: `serde_urlencoded`. **Not** `form_urlencoded`. |
| Static files baked into the binary | `rust-embed` | `mime-guess`, `include-exclude` |

### HTTP client
| Job | Crate | Features |
|---|---|---|
| Call an API | `reqwest` | no defaults; `rustls`, `json`, plus `form` / `multipart` / `http2` as needed |
| Fake API in tests | `wiremock` (dev) | — |

### Async
| Job | Crate | Features |
|---|---|---|
| Runtime | `tokio` | `macros`, `rt-multi-thread` for servers and bots, `rt` for CLI tools; plus `net`, `signal`, `time`, `sync`, `fs`, `io-util` as needed; `test-util` in dev |
| Graceful shutdown (`CancellationToken`, `TaskTracker`) | `tokio-util` | `rt` |
| Join / select | `tokio::join!` / `tokio::select!` | Built in, no extra crate |
| Stream combinators, `join_all` | `futures` | **Not** `futures-lite` |
| Cron-style scheduled jobs | `tokio_schedule` | For simple intervals use `tokio::time::interval` |

### HTML templates
| Job | Crate | Features |
|---|---|---|
| Server-side HTML | `askama` | defaults; `serde_json` if templates use the `json` filter |

**Not** minijinja.

### Database
| Job | Crate | Features |
|---|---|---|
| SQLite from async code (servers, bots) | `sqlx` | no defaults; `sqlite-bundled`, `runtime-tokio`, `migrate`, `macros`; plus `derive`, `chrono` as needed |
| SQLite from sync code (desktop / CLI without tokio) | `rusqlite` | `bundled` |

**Not** sea-orm (use plain SQL with sqlx) or polodb. Don't add Postgres/MySQL without asking me.
**Avoid sqlx and rusqlite in the same project.** Both link `libsqlite3-sys`, and only one version of it is allowed per project.

### Data formats
| Job | Crate | Features |
|---|---|---|
| Serialization | `serde` | `derive` |
| JSON | `serde_json` | `preserve_order` only if key order matters |
| Map that keeps insertion order | `indexmap` | `serde` if serialized |
| Hand-written data / config files | `ron` | — |
| Env-based config | `dotenvy` + `std::env` | — |

### Errors and logging
| Job | Crate | Features |
|---|---|---|
| Error types in modules / libraries | `thiserror` | — |
| Catch-all errors in `main` / binaries | `anyhow` | — |
| Logging | `tracing` | — |
| Log output | `tracing-subscriber` | `env-filter` |
| Log files with rotation | `tracing-appender` | **Not** `file-rotate` |

Use `tracing` macros for logging. Never use `println!` for logs, or the `log` crate.

### Dates and times
| Job | Crate | Features |
|---|---|---|
| Dates, times, durations | `chrono` | no defaults; `clock`, `std`; plus `serde` if serialized |
| Named time zones | `chrono-tz` | — |

**Not** jiff. Don't add `time` directly (it may show up indirectly through cookies; that's fine).

### Security and crypto (RustCrypto family only)
| Job | Crate | Features |
|---|---|---|
| Password hashing | `argon2` | — |
| HMAC | `hmac` | — |
| SHA-256 / SHA-512 | `sha2` | — |
| SHA-1 (legacy protocols only, e.g. OAuth 1.0a) | `sha1` | — |
| Constant-time comparison | `subtle` | — |
| Public-key signatures | `p256` (ECDSA) or `ed25519-dalek` (Ed25519) | **Not** `ring` |
| Random numbers | `rand` | — |
| Raw OS random bytes (only when `rand` isn't in the project) | `getrandom` | — |
| IDs | `uuid` | `v4`, plus `serde` if needed |
| Base64 / hex | `base64` / `hex` | — |
| Read a password from the terminal | `rpassword` | — |

Never write your own crypto, and never compare secrets with `==`; use `subtle`.

### Text and HTML parsing
| Job | Crate | Features |
|---|---|---|
| Scrape HTML (CSS selectors) | `scraper` | If `ego-tree` is needed directly, use the same version scraper depends on |
| Regular expressions | `regex` | — |
| URLs | `url` | — |
| `%`-escaping | `percent-encoding` | — |
| Unicode normalization | `unicode-normalization` | — |

### Command line
| Job | Crate | Features |
|---|---|---|
| Arguments | `clap` | `derive`; plus `env` for env-var fallback |

### Files, images, misc
| Job | Crate | Features |
|---|---|---|
| Temporary files in tests | `tempfile` (dev) | — |
| gzip / deflate | `flate2` | — |
| Images | `image` | no defaults; only the formats used (`png`, `jpeg`) |
| QR codes | `qrcode` | no defaults; `svg` for SVG output |
| Clean Windows paths | `dunce` | — |

### Desktop apps
| Job | Crate | Features |
|---|---|---|
| GUI | `eframe` + `egui` | `eframe`: no defaults; `default_fonts`, `wgpu` |
| Native file dialogs | `rfd` | — |

**Not** gpui / gpui-kit in new projects.

### System tools
| Job | Crate | Features |
|---|---|---|
| Parallel loops | `rayon` | — |
| Fast hash map (trusted keys) | `rustc-hash` | — |
| Unix system calls | `rustix` | only the modules used (`fs`, `process`) |
| Move to trash instead of deleting | `trash` | — |
| Disk / CPU / memory info | `sysinfo` | no defaults; `system` and/or `disk` |
| Raw Windows API (only when no safe crate covers it) | `windows-sys` | only the `Win32_*` modules used |

### Discord bots
| Job | Crate | Features |
|---|---|---|
| Bot framework | `poise` | — |

---

## Starting a new web app

```sh
cargo add axum --features macros
cargo add tower-http --features fs,trace
cargo add tokio --features macros,rt-multi-thread,net,signal
cargo add askama
cargo add sqlx --no-default-features --features sqlite-bundled,runtime-tokio,migrate,macros,derive,chrono
cargo add serde --features derive
cargo add serde_json
cargo add chrono --no-default-features --features clock,std,serde
cargo add thiserror anyhow tracing dotenvy
cargo add tracing-subscriber --features env-filter
cargo add --dev tower --features util
cargo add --dev http-body-util tempfile
```

Add only what the project needs on top of that, for example:

```sh
cargo add reqwest --no-default-features --features rustls,json
cargo add axum-extra --features cookie-private,cookie-key-expansion
cargo add argon2 rand
cargo add clap --features derive,env
```

Commit `Cargo.lock` for applications.

---

## Crates that must be upgraded together

If you change the version of one of these, change its partners in the same commit:

| Crates | Why |
|---|---|
| `sqlx` ↔ `rusqlite` | Both link `libsqlite3-sys`, and only one version is allowed per project |
| `hmac` ↔ `sha1` ↔ `sha2` | They must share the same `digest` version |
| `scraper` ↔ `ego-tree` | scraper's tree types come from ego-tree |
| `eframe` ↔ `egui` | Released together, always the same version |
| `axum` ↔ `axum-extra` | axum-extra follows axum's releases |

If the latest release of one isn't compatible with its partner yet, stay one release back on the other and tell me.

---

## Converting a project (only when I ask)

Do the steps in order. Each step must pass `cargo build` and `cargo test` before the next one. Make one commit per step.

1. **Replace the crates on the "Not" lists:**
   - `futures-lite` → `futures`
   - `form_urlencoded` → axum extractors or `serde_urlencoded`
   - `file-rotate` → `tracing-appender`
   - `jiff` → `chrono`
   - `minijinja` → `askama`
   - `sea-orm` → `sqlx`
   - `polodb` → `sqlx`
   - `ring` → RustCrypto
   - `gpui` → `egui`

   For the bigger ones (minijinja, sea-orm, polodb, ring, gpui), show me a short plan before starting.
2. **Run `cargo upgrade --incompatible`** (from `cargo-edit`; install it if it's missing) to move everything to the latest releases.
3. **Fix the breaking changes.** Known ones:
   - reqwest 0.12 → 0.13: the `rustls-tls` feature is now called `rustls`.
   - rand 0.8 → newer: `thread_rng()` → `rng()`, `gen()` → `random()`, `gen_range()` → `random_range()`.
   - askama 0.14 → newer: filter and derive syntax changed.
4. **Trim features:** replace tokio `full` with the features actually used, and turn off unneeded defaults.
5. **Finish with** `cargo clippy` and `cargo tree -d`. Report anything that couldn't follow these guidelines.

---

# 3. SQLite definitions

Use SQLite via sqlx (tokio, bundled SQLite) with these rules, and record them in CLAUDE.md:

Connection (SqliteConnectOptions, never a bare URL):
- journal_mode WAL, synchronous NORMAL, foreign_keys ON, busy_timeout 5s, create_if_missing.
- SQLite has a single writer: use a write pool with max_connections(1) for all writes, and a separate read_only(true) pool for reads.

Schema:
- Every table is STRICT. Allowed types only: INTEGER, REAL, TEXT, BLOB, ANY.
- Mapping: bool → INTEGER CHECK (x IN (0,1)); datetime → TEXT ISO 8601 UTC; money → INTEGER cents; UUID → TEXT; JSON → TEXT CHECK (json_valid(x)); max length → TEXT CHECK (length(x) <= N).
- NOT NULL by default; id INTEGER PRIMARY KEY; foreign keys with explicit ON DELETE and an index on each FK column.

Gitignore *.db, *.db-wal, *.db-shm.
