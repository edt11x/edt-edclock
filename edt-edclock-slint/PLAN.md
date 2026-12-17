# Plan — edt-edclock-slint

## Done (v0.2.2)

- Calendar rebuilds when the local date changes; view follows if still on the current month.
- Local timezone abbreviation under the main time.
- Taipei / Pune / UTC 12-hour world-clock lines.
- Tighter vertical spacing above the calendar.

## Done (v0.2.1)

- Lower-right clipboard square (Windows phrase `iShouldaBoughtAServerTech!` via `arboard`).

## Done (v0.2.0)

- Ubuntu rustc / lockfile v4 diagnosis and crate edition + lockfile v3.
- `.deb` builder and Fedora `install.sh` with runtime/build deps.
- Shared calendar date, unit tests, CLI/version in the title bar.
- Global commit-workflow skill + workflow.

## Next

- Build the `.deb` in Ubuntu 22.04 (or equivalent) if Ubuntu 22.04 / Debian 12 glibc is required.
- Optional: RPM via `fpm` or `cargo generate-rpm`.
- `cargo clippy` / `rustfmt` once those components are installed (not on this Fedora rustc package).
- Event markers on calendar days (called out in MEMORY.md).
- Confirm `package-lock.json` at the repo root (Electron app) separately; it was not part of this landing.

## Done (Dec 17, 2026, still v0.2.2)

- Clean release rebuild, `./install.sh`, 26 tests passed.
- Built `dist/edt-edclock-slint_0.2.2_amd64.deb` and committed it with `git add -f` (dist/ is gitignored).

## Next (added)

- The 0.2.2 `.deb` built on this Fedora needs glibc 2.43; build on an older distro if Ubuntu 24.04 / Debian 13 support is needed.
