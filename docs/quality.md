# Dependency and mutation checks

Run these commands from the repository root on a Linux host. The clean workspace uses Rust 1.100.1 and Node 26.15.1 with npm 11.21.3. Install the tools into the ignored local tools directory. For coverage and the ordinary core checks, see [local project testing](core.md#verification-and-coverage).

```sh
cargo install --locked --version 0.22.3 cargo-deny --root target/tools
bash scripts/audit.sh
cargo install --locked --version 27.1.0 cargo-mutants --root target/tools
bash scripts/mutation.sh
cargo test --locked --release -p storage --test stability -- --ignored
```

The [scheduled workflow](../.github/workflows/scheduled.yml) runs on hosted runners every Tuesday at 06:17 UTC and on manual dispatch. Dependency review, mutation results and extended-test logs are separate artifacts. The smoke step runs when the benchmark harness is present. CodeQL runs on main with the repository read permission and permission to publish security findings. It analyzes Rust, JavaScript/TypeScript, Python and Actions using [no-build mode](https://docs.github.com/en/code-security/how-tos/find-and-fix-code-vulnerabilities/manage-your-configuration/codeql-for-compiled-languages). Generated code may be absent from that analysis. Scheduled checks and CodeQL publication require independent confirmation on GitHub.

## Dependency review

The audit reads lockfiles, fetches dependencies, checks [RustSec](https://github.com/RustSec/advisory-db), enforces [allowed licenses and sources](../scripts/deny.toml) on the Cargo graphs, and inventories each npm lockfile. It runs `npm audit` without dependency lifecycle scripts. An advisory database or npm service outage may require a later rerun. Treat a failed fetch as missing evidence.

The npm license test rejects unreviewed terms and missing license fields. A scoped allowlist covers the Inter font with its OFL text, Lightning CSS with MPL-2.0 and the Sharp native build tools with LGPL components. Keep the font notice in the distribution. The native build tools belong only on build hosts. Review terms again before shipping changed package families or native code. A Cargo warning about an unused license in one workspace is expected when a different workspace needs the shared allowance. There are no ignored advisories. Update the [Dependabot list](../.github/dependabot.yml) when new workspace manifests appear, including Android Gradle.

The audit writes logs and target-specific notices under `target/reports/audit`. This checks metadata and packaging inputs. Verify that the actual release includes the notices as described in [provenance](provenance.md).

Several macOS dependencies omit the license file from their published crate. The fallback in [the notice generator](../web/scripts/notices.mjs) checks the source revisions recorded in Cargo's package archives. The bundled [MIT notice](../scripts/licenses/objc2-MIT.txt) comes from [objc2's repository](https://github.com/madsmtm/objc2/blob/4fc083f1c6d6784577e38b0ee8dbd344481e2fd2/LICENSE.txt). Later objc2 crates also carry the [SDK licensing note](https://github.com/madsmtm/objc2/blob/d7d2fa23ceaa5e6096c923b081040e5d81b3b9df/LICENSE.md). The [dispatch 0.2.0 manifest](https://github.com/SSheldon/rust-dispatch/blob/82d6c7a5b75dc0c71c3f46f87bb6c16a476f7748/Cargo.toml) declares Steven Sheldon and MIT without a license file. Its notice uses the same author's MIT text. Recheck these inputs when updating the pinned revisions.

The 2026-12-21 verification used the crates.io index for [cargo-deny](https://index.crates.io/ca/rg/cargo-deny) and [cargo-mutants](https://index.crates.io/ca/rg/cargo-mutants), and upstream tags for [CodeQL v4.39.7](https://github.com/github/codeql-action/releases/tag/v4.39.7) and [setup-node v7.2.0](https://github.com/actions/setup-node/releases/tag/v7.2.0). All four current Cargo graphs and both npm lockfiles passed the local audit on that date.

## Mutation and extended tests

The mutation script copies the root crates, pinned manifests and fixtures to a unique temporary directory. This avoids duplicating unrelated client build trees. The script removes only its own scratch directory on exit. Set `MUTATION_JOBS` to change parallelism from two workers. The output lives in `target/reports/mutants.out/` and rotates on later runs. Inspect missed edits, diffs and timeouts there before rerunning. Mutations run against the tests from the entire root workspace. There are no skipped files or mutant filters.

The 2026-12-21 Linux ARM64 run tested 156 mutations. Tests caught 153, three could not compile and none survived or timed out. The unbuildable mutations required missing Default implementations on Control, Recording and NamedTempFile. This evidence covers the root crates only. It does not establish rendering quality or full platform compatibility.

The extended storage tests replay 100,000 deterministic edits with periodic offline resumes and exercise all single-bit changes and truncated prefixes of the Rowan fixture. These bounded inputs do not replace ongoing fuzzing.
