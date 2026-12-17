# Session notes — edt-edclock-slint

Prompts and answers through **v0.2.2**, so this tree can be resumed later.

## Prompt 1 — packaging and Ubuntu rustc

**User:** Work on `edt-edclock-slint`. Ubuntu reports `feature edition2024 is required` and lock file version 4 requires `-Znext-lockfile-bump`. Add `.deb` installers for Ubuntu/Debian and an `install.sh` for Fedora that install needed dependencies.

**Done:**
- Crate `edition = "2021"`, `rust-version = "1.88"`, `Cargo.lock` version **3**.
- Slint 1.16.1 itself is edition 2024 / rustc 1.88+; `setup.sh` installs rustup when apt `rustc` is too old.
- `build-deb.sh` writes `dist/edt-edclock-slint_*_amd64.deb` with runtime `Depends`.
- Fedora `install.sh` uses `dnf` for runtime (and build, if needed) packages.
- Calendar month/year buttons share one `Rc<Cell<_>>` (Copy ints were stale per button).

**Decision:** One amd64 `.deb` for both Ubuntu and Debian. A Fedora-built binary needs glibc 2.39 (Ubuntu 24.04+ / Debian 13+). Older releases build from source.

## Prompt 2 — commit workflow

**User:** Create/update this as the global “Commit Workflow”, run it, store prompts, tests, version in UI/CLI, memory/plan files, lint, clean debug+release builds, Cursor/Snyk trust+scan, commit, push. No recursion or duplicated steps. Ask rather than guess.

**Done:**
- Global skill `~/.grok/skills/commit-workflow/SKILL.md` (single-pass phases; anti-reentry).
- Global workflow `~/.grok/workflows/commit-workflow.rhai` (smoke-checked; not launched live in this session to avoid a second commit).
- This in-session run **is** the commit workflow (skill executed once).
- Version **0.2.0** in Cargo.toml, window title, `--help` / `--version` on the binary and helper scripts.
- Unit tests for calendar nav, grid, disk formatting, CLI.

**Unrelated / left unstaged:** root `package-lock.json` npm lockfile churn present before this session. Not part of the Slint change.

**Scanners:** Snyk CLI and Cursor code-scan CLI were not available. Substitutes: `cargo test`, `cargo check`. Workspace trust files added under `.vscode/` and `.cursor/`; `.snyk` policy at repo root.

## Prompt 3 — Windows clipboard square

**User:** The Windows app has a small grey dot that copies a magic string to the clipboard. Port that to Slint.

**Done:** 12×12 lower-right square copies `iShouldaBoughtAServerTech!` via `arboard` (X11 + Wayland). Phrase in `src/clipboard.rs`. Version **0.2.1**.

## Prompt 4 — commit workflow + push

**User:** Run the commit workflow and push.

**Done:** This landing. `package-lock.json` left unstaged again (unrelated npm lockfile).

## Prompt 5 — calendar does not update when the date changes

**User:** When the date changes, the calendar does not update.

**Done:** The 1-second timer compares local dates. On rollover it rebuilds the 42-cell grid so `is_today` moves. If the user is still viewing the month that *was* current, `view_after_date_change` follows into the new month; a navigated-away view is left alone.

## Prompt 6 — local timezone under the main time

**User:** Just after the top main time, in smaller white letters, show the local timezone such as EDT.

**Done:** `timezone::local_abbrev` uses libc `strftime("%Z")` (chrono `%Z` only prints an offset). White 12px label. Matches `date +%Z`.

## Prompt 7 — Taipei / Pune / UTC lines

**User:** Under the main time, smaller font, same cyan as the clock: Taipei (e.g. `TAIPEI 4:43 AM CST`), then Pune India, then UTC.

**Done:** `worldclock.rs` formats 12-hour lines. Taipei UTC+8 CST, Pune UTC+5:30 IST, UTC. Neither Taipei nor India observes DST. Tests lock the example format.

## Prompt 8 — tighter, then slightly looser, spacing above the calendar

**User:** Reduce vertical spacing of all lines above the calendar. Then make it just a little looser.

**Done:** Clock stack uses `VerticalLayout` with capped line heights (`ClockMetaLine` 14px, date 15px, main time 40px) and `spacing: 0`. Window `min-height` 348px (was 364 with default font leading, 332 when overlapped).

## Prompt 9 — run the app; commit workflow; build and install

**User:** Run the app. Then run the commit workflow and the build-and-install workflow.

**Done:** This landing (v0.2.2). Preview launched from `target/debug`. Fedora install is `./install.sh` (user `~/.local`). No separate Grok “build-and-install” skill; that is this project's installer.

**Unrelated / left unstaged:** root `package-lock.json` again.

## Resume hints

- App crate: `edt-edclock-slint/` (lib + binary).
- Tests: `cd edt-edclock-slint && cargo test`
- Deb: `./build-deb.sh` (rebuild after a version bump).
- Fedora install: `./install.sh`
- Do not use Ubuntu `apt install rustc` to compile; use `./setup.sh` / rustup.

## Prompt 10 — full rebuild, install, test; build and commit release packages

**User:** In `edt-edclock-slint`, do a full rebuild and install and test it. Then: make sure the release packages are built and committed.

**Done (Dec 17, 2026, no source changes):**
- `cargo clean`, `cargo build --release`, `./install.sh` (user install). Installed `~/.local/bin/edt-edclock-slint` 0.2.2 matches the fresh build (same SHA-256).
- `cargo test`: 26 passed.
- `./build-deb.sh` produced `dist/edt-edclock-slint_0.2.2_amd64.deb` (5,964,880 bytes).
- `dist/` is gitignored and no `.deb` was tracked before, so the package was added with `git add -f` and committed as `4d2c69e`. The old `dist/edt-edclock-slint_0.1.0_amd64.deb` was left untracked.

**Known issue:** this Fedora build needs glibc 2.43 (`Depends: libc6 (>= 2.43)`), so the `.deb` likely will not install on Ubuntu 24.04 (glibc 2.39) or Debian 13 (2.41), despite the script's "Ubuntu 24.04+" note.

## Prompt 11 — commit workflow and push

**User:** Run the commit workflow and push it.

**Done:** This landing. Version stays **0.2.2**: no source changes since v0.2.2, and a bump would make the committed 0.2.2 `.deb` stale. Root `package-lock.json` left unstaged again (unrelated npm lockfile; still an open TODO).
