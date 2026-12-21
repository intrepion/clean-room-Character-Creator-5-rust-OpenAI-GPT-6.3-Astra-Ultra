# Private project sync

The web editor can publish and retrieve named projects from an optional Sitterlight server. Each publication saves an entire project including names, variations, edit history and recovery information inside the project file. No photos, separate local library entries, GLBs or device settings are sent. A server account is unnecessary for editing, exporting or reopening offline. The default editor makes no sync request. A desktop file can be imported into the web editor, published, then recovered with **Save** and opened again on desktop.

## Try it on one machine

Build the [web editor](web.md) and run `npm run preview` inside `web/`. Open `http://127.0.0.1:4321/`. In a second terminal at the repository root, build the service. Keep the token in a password manager and use a private terminal. The commands print the token once for entry into the dialog. Stop the server with Ctrl+C. To return to the same account, supply the original owner and token.

Linux and macOS with Bash

```sh
cargo build --locked --release --manifest-path server/Cargo.toml
umask 077
mkdir -p "$HOME/.sitterlight"
token=$(server/target/release/sitterlight-server --new-token)
printf '%s\n' "$token"
SITTERLIGHT_CREDENTIALS="alice:$token" SITTERLIGHT_DB="$HOME/.sitterlight/vault.sqlite3" server/target/release/sitterlight-server
unset token
```

Windows with PowerShell and a private profile folder

```powershell
cargo build --locked --release --manifest-path server/Cargo.toml
New-Item -ItemType Directory -Force -Path "$HOME/.sitterlight"
$token = & ./server/target/release/sitterlight-server.exe --new-token
Write-Output $token
$env:SITTERLIGHT_CREDENTIALS = "alice:$token"
$env:SITTERLIGHT_DB = "$HOME/.sitterlight/vault.sqlite3"
& ./server/target/release/sitterlight-server.exe
Remove-Item Env:SITTERLIGHT_CREDENTIALS
Remove-Variable token
```

1. Edit the character. Click the current project name, then **Private sync**. Leave the server at `http://127.0.0.1:8787`. Enter project ID `rowan` and the token. Choose **Publish**. The dialog confirms revision 1.
2. Choose **Open latest as copy**. Change the jaw on that new copy. Publish to the same ID with the same token. This makes revision 2.
3. Reopen the original local copy from **Open project** and make a different edit. Publishing it to the same ID reports a conflict. Use a new project ID to keep the alternate version remotely, or use **History** to open either published revision as another local copy. Both local edits remain available.
4. Disconnect, close and reopen the installed web editor. Work continues locally. Reconnect and publish manually. After a lost response, repeat **Publish** with the same unchanged local copy, token, server and project ID. The original receipt prevents a duplicate committed revision.

Closing the dialog or changing the origin clears the token field. Sitterlight stores a numeric revision in browser local storage under an opaque SHA-256 key scoped to the editor base path, server origin, token, project ID and local copy. The token is never written to the project or deliberately saved by the app. Browser password managers and extensions have their own policies. Clearing site data or rotating a token removes the link to the previous publication. Open the latest remote copy first or choose a new project ID to preserve divergent work. Recovery uses explicit copies. There is no automatic merge or background queue.

## Administration and trust

| Environment variable | Meaning and default |
| --- | --- |
| `SITTERLIGHT_CREDENTIALS` | Required comma-separated `owner:token` pairs. Each owner and token must be unique. Generate each 64-digit hexadecimal token with `--new-token`. |
| `SITTERLIGHT_DB` | SQLite path. Defaults to `sitterlight.sqlite3` in the working directory. Prefer a private directory outside the checkout. |
| `SITTERLIGHT_LISTEN` | Numeric loopback address and port. Defaults to `127.0.0.1:8787`. |
| `SITTERLIGHT_ORIGIN` | Exact editor origin including any nondefault port, without a path or trailing slash. Defaults to `http://127.0.0.1:4321`. Only HTTPS or local HTTP origins are accepted. |

The server binds only to loopback. Check liveness using `curl --fail http://127.0.0.1:8787/healthz`. For a remote installation put the loopback service behind a separately managed HTTPS gateway. Forward the RPC path and Authorization header intact. Restrict allowed hosts, request sizes, connections, request rates, timeouts and disk usage at that gateway. Do not record tokens, request bodies or responses in logs. Disable intermediary caches. Serve the editor from a trusted origin and set that exact origin at startup. Browser CORS permits only the configured editor origin. Any script served from the same origin shares its browser trust, including other projects hosted at different subpaths. Prefer a dedicated origin for sensitive projects. Local HTTP and private network access may be blocked from public websites by browser policy. See [OWASP REST security guidance](https://cheatsheetseries.owasp.org/cheatsheets/REST_Security_Cheat_Sheet.html).

Each bearer token grants all operations on one owner namespace. The server compares SHA-256 digests of received tokens against every configured digest using constant-time equality. Project queries always use the authenticated owner. Keep credentials in a protected service environment. A local administrator or a process able to inspect that environment can read them. Rotate or revoke by changing the configuration and restarting. Reassigning an owner ID grants its existing history to the new token. Data is readable by the server operator. Use encrypted storage and backups as appropriate. SQLite stores documents and receipts in plaintext. History is retained until the operator removes the data. There is no public registration, user-facing deletion API, server hosting in Pages, or live collaborative editing.

## Protocol and persistence

The public contract is [vault.proto](../server/proto/vault.proto). Send a [Connect unary POST](https://connectrpc.com/docs/protocol/) to `/sitterlight.sync.v1.Vault/Publish`, `/Read` or `/History` under that same service prefix with `Authorization: Bearer <token>`, `Connect-Protocol-Version: 1` and `Content-Type: application/json` or `application/proto`. The authenticated owner and project ID define the authoritative revision stream. Owner, project and request IDs are 1–64 ASCII letters, digits, hyphens or underscores. Revisions are positive unsigned 32-bit integers.

| Method | JSON input and output |
| --- | --- |
| Publish | Send `projectId`, `expectedRevision` (0 for new), a unique `requestId` per owner and `document` containing the complete UTF-8 .sitterlight file as a JSON string. Receive `revision` and `fingerprint`. |
| Read | Send `projectId` and optional `revision` (0 for latest). Receive `revision`, `document` and `fingerprint`. |
| History | Send `projectId` and optional `before` (exclusive, 0 for newest). Receive up to 50 descending `items` with revision and fingerprint. Use the last revision as the next cursor. The empty list may be omitted. |

The service caps RPC bodies and messages at 4 MiB, project bytes at 2 MiB and handlers at 12 seconds. Each configured owner has a 60-call, one-minute window. Failed authentication shares a separate bucket. Limits reset at restart. One SQLite connection serializes database work on blocking workers. This suits a small private service. Protect larger installations with additional gateway controls. The desktop and browser remain usable if the service is offline.

The service replays each submitted document using shared Rust storage and engine validation, verifies checkpoints, and computes the fingerprint. A transaction checks the receipt and current revision before inserting the immutable document and receipt together. Reusing a request ID with different bytes, project or base returns `already_exists`. An unchanged retry returns its original receipt even after restart. A stale base returns `aborted`. A missing or inaccessible project returns `not_found`. Malformed input returns `invalid_argument`. A damaged saved revision returns `data_loss`. On timeout, the database operation may already have committed. The browser derives its retry ID from the local binding, base revision and document bytes. Incoming replies are bounded, then the project is decoded before opening a separate local copy.

## Backups and upgrades

Before each upgrade, stop the service, preserve the current executable and environment securely, then take a fresh [SQLite backup](https://www.sqlite.org/backup.html) with the sqlite3 CLI. For example from the private data directory on Linux or macOS, choose an unused filename.

```sh
cd "$HOME/.sitterlight"
sqlite3 vault.sqlite3 ".backup 'vault-preupgrade.sqlite3'"
sqlite3 vault-preupgrade.sqlite3 'PRAGMA integrity_check; PRAGMA foreign_key_check;'
```

Expect `ok` and no foreign-key errors. At startup an immediate transaction applies [001.sql](../server/migrations/001.sql) for immutable revisions and [002.sql](../server/migrations/002.sql) for receipts, tracked by SQLite `user_version`. A newer unknown schema is rejected. To roll back, stop the service, retain the failed database separately and point the previous executable at a fresh copy of the verified backup. Confirm health and read a known revision before accepting writes. Keep later publications separately for manual reconciliation. No destructive downgrade is performed.

## Verification and packaging

```sh
cargo fmt --manifest-path server/Cargo.toml --check
cargo clippy --manifest-path server/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path server/Cargo.toml --locked
cargo build --manifest-path server/Cargo.toml --locked --release
node web/scripts/notices.mjs server/Cargo.toml x86_64-unknown-linux-gnu > server/target/notices.txt
# Linux coverage after installing the pinned tools in docs/core.md
bash server/coverage.sh
# After the browser prerequisites in docs/web.md
cd web
npm run build
SITTERLIGHT_TEST_SERVER="$PWD/../server/target/release/sitterlight-server" npm test
```

On Windows, set `$env:SITTERLIGHT_TEST_SERVER = (Resolve-Path ../server/target/release/sitterlight-server.exe).Path` in the web directory and run `npm test`. The test uses an ephemeral listener, disposable credentials and an isolated test database. The server workflow runs the real browser publication and conflict test separately from the offline-only web workflow. No deployment occurs. Include the repository license and generated notices with distributions, substituting the actual release target triple for the example. Keep the project database and credentials outside release packages.

Linux ARM64 on 2026-12-21 covered 338/346 service lines and 60/62 branches with cargo-llvm-cov 0.9.4 and nightly-2026-12-18. [Per-file baselines](../server/coverage-floors.json) cover every Rust source under `server/src`. The remaining paths include the elapsed limit window, defensive URI validation, platform failures and revision exhaustion. Build-script code, generated protobuf and router bindings, and test harnesses are outside that production gate. Generated examples are ignored by rustdoc. The HTTP tests exercise real binary and JSON requests, startup, an old database, malformed inputs, competing revisions, rollback, restart, authorization and recovery. No production HTTPS deployment or public load was tested.

Versions checked against the [official crates.io index](https://index.crates.io/config.json) on 2026-12-21 include [ConnectRPC](https://crates.io/crates/connectrpc) and its generator 0.10.0, buffa 0.9.2, protox 0.10.0, Axum 0.8.9, Tokio 1.55.0, tower-http 0.7.1, rusqlite 0.44.0 with bundled SQLite, sha2 0.11.3, subtle 2.6.1, getrandom 0.4.4, reqwest 0.13.5 and tempfile 3.27.0. See the independent [manifest](../server/Cargo.toml) and [lockfile](../server/Cargo.lock). Pure Rust descriptor generation keeps protoc out of the build. Bundled SQLite needs a C compiler. The existing [license and advisory audit](quality.md) includes this workspace.
