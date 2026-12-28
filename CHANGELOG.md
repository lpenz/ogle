# Changelog

Notable, user-facing changes to **ogle**.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Changes that only affect internal code, tests or CI are summarized in a single
line; individual commits of that kind are not listed.

## [Unreleased]

## [2.3.9] - 2026-12-28

### Added

- Print a `<O> <time> change detected` line before the reprint of the command
  and the output that changed.
- The subprocess exit status line now includes a timestamp.

### Changed

- Declared Rust 1.88 as the minimum supported Rust version in `Cargo.toml`,
  so an incompatible toolchain fails with a clear error instead of a build
  failure.

### Fixed

- No longer panic when a subprocess output stream ends unexpectedly; the run
  is finished gracefully instead.
- Generate the man page and shell completions in the Cargo profile directory
  with the new `OUT_DIR` layout, fixing packaging.
- Corrected the long `--help` text (and man page) to describe the actual
  interactive keys.

## [2.3.8] - 2026-04-13

No user-facing changes: man page generation migrated to `clap2man`; dependency updates.

## [2.3.7] - 2026-03-12

### Fixed

- Exit immediately with an error message when the command cannot be started
  (for example, a nonexistent command), instead of continuing to loop.

## [2.3.6] - 2026-03-08

### Fixed

- Fish completion now wraps `command` and no longer tries to complete
  filenames.

## [2.3.5] - 2026-03-08

No user-facing changes: CI and dependency updates.

## [2.3.4] - 2026-03-08

### Added

- Shell completions for bash, zsh and fish, generated automatically at build
  time and installed by the packages.

## [2.3.3] - 2026-02-12

### Changed

- Clearer, non-repeating messages when quitting, distinguishing graceful from
  forced exits.

## [2.3.2] - 2026-02-05

### Added

- Signal exits now show the signal name in addition to its number.
- The exit reason is shown when the user requests it (for example, after
  pressing `q` or `k`).

### Changed

- Updated dependencies, including a security fix in `bytes`.

## [2.3.1] - 2026-02-02

### Changed

- Interactive keys now take effect immediately, without pressing ENTER, and
  are no longer echoed.

## [2.3.0] - 2026-02-02

### Added

- CTRL+D now quits gracefully, and CTRL+C kills the subprocess and quits.

### Fixed

- `-z`/`--until-success` could fail to stop because reading stdin blocked
  keyboard polling.

## [2.2.1] - 2025-08-31

No user-facing changes: dependency updates.

## [2.2.0] - 2025-08-17

### Added

- The status line now shows how many consecutive runs produced unchanged
  output (`unchanged N`).

## [2.1.12] - 2025-08-16

### Fixed

- No longer panic on terminal I/O errors, such as a broken pipe when the
  output is piped.
- Avoided a panic in the conversion of durations.

## [2.1.11] - 2025-08-13

### Changed

- The sleep countdown now shows a spinner and refreshes at the regular
  refresh rate.

## [2.1.10] - 2025-08-04

### Fixed

- `--until-success` and `--until-failure` did not stop ogle.
- More robust detection of changed output.

## [2.1.9] - 2025-07-12

### Added

- `k` command: kills the running subprocess and quits.

### Changed

- The `+ <command>` header now uses the standard `<O>` prefix.

## [2.1.8] - 2025-07-12

### Added

- `q` command: quits after the current run is over.

## [2.1.7] - 2025-07-09

### Fixed

- The command line and output were reprinted even when the output had not
  changed.
- Improved the handling of the sleep deadline, making the countdown correct.

## [2.1.6] - 2025-07-08

### Added

- Pressing ENTER exits ogle after the current run, instead of requiring
  CTRL+C.

## [2.1.5] - 2025-07-06

No user-facing changes: refactoring into the current layered architecture.

## [2.1.4] - 2025-07-04

### Fixed

- Fixed the progress bar overhead calculation, which could overflow the
  terminal width.

## [2.1.3] - 2025-07-03

No user-facing changes: dependency updates and lint fixes.

## [2.1.2] - 2025-06-17

### Added

- RPM packages are now generated in CI.

### Changed

- Migrated to Rust edition 2024.

## [2.1.1] - 2025-04-08

No user-facing changes: dependency and CI updates.

## [2.1.0] - 2025-01-29

### Added

- Each run's output is now preceded by the command line (`+ <command>`).
- ogle's own messages now use `<O>` instead of `=>`, followed by the current
  time, making them easy to tell apart from the command output.

## [2.0.2] - 2024-09-28

### Added

- `-e`/`--until-failure`: loop until the command exits with a failure.

## [2.0.1] - 2024-03-30

### Fixed

- Startup panic caused by initializing two async runtimes.

## [2.0.0] - 2024-03-10

### Changed

- **Breaking:** removed `-c`/`--shell`. Invoke a shell explicitly if needed
  (for example, `ogle -- sh -c 'cmd'`).
- **Breaking:** the crate no longer exposes its internals as public library
  API.

## [1.4.8] - 2024-01-27

### Changed

- Status messages now consistently include the current time.

## [1.4.7] - 2023-12-13

No user-facing changes: flake and lock file updates.

## [1.4.6] - 2023-08-19

### Changed

- Error reporting now uses `color-eyre`.
- Dependency updates.

## [1.4.5] - 2023-04-05

No user-facing changes: dependency updates.

## [1.4.4] - 2023-01-21

No user-facing changes: dependency updates.

## [1.4.3] - 2023-01-07

No user-facing changes: dependency updates and lint fixes.

## [1.4.2] - 2022-11-08

No user-facing changes: package publishing updates.

## [1.4.1] - 2022-10-01

No user-facing changes: dependency updates.

## [1.4.0] - 2022-06-02

No user-facing changes: dependency updates and internal simplifications.

## [1.3.4] - 2021-08-08

No user-facing changes: release automation only.

## [1.3.3] - 2021-08-08

No user-facing changes: release automation only.

## [1.3.2] - 2021-08-08

### Added

- Man page (`ogle.1`), generated at build time.
- Debian packages (`.deb`) published to packagecloud, and prebuilt binaries
  attached to GitHub releases.

## [1.3.1] - 2021-02-01

### Fixed

- `--help` and `--version` no longer exit with an error status.
- The sleep progress bar no longer overflows the terminal width.

## [1.3.0] - 2021-01-31

### Added

- A line with the process exit code, shown when it is not zero.

### Changed

- The progress bar is now proportional to the previous run's running and
  sleeping durations.

### Fixed

- Correct handling of executions that output fewer lines than the previous
  one.
- Fixed progress bar blinking.

## [1.2.0] - 2020-10-24

### Added

- Status bar with progress indication and a spinner.

## [1.1.0] - 2020-10-11

### Added

- stderr is now monitored along with stdout.

## [1.0.1] - 2020-10-04

### Fixed

- Fixed the name of the binary, which is now `ogle`.

## [1.0.0] - 2020-10-04

### Added

- First release: runs a command periodically and shows its output only when
  it changes.
- `-p`/`--period` to set the interval between executions.
- `-z`/`--until-success` to loop until the command succeeds.
- `-c`/`--shell` to run the command through a shell.
