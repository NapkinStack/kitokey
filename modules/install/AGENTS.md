# install — local instructions

## What this module does not do

- It builds no program of a module: each module's `release` leaves its own in `dist/<module>/`; this one
  assembles them (`assembles` in the manifest, `nstack release` runs them first). One exception, no
  module's: `kitokey-llm`, llama.cpp's server (ADR-0020), built by `llm/build.sh` from the source
  `llm/PIN` names — in the spec's `%build` from Source1, else by `scripts/release.sh` in the package's
  container, unless `dist/llm/built-for` names that system or says `stand-in` (the e2e's): one built for
  another system, or that says none, is built again (#1445); on the Mac, with Metal. On Windows,
  llama.cpp's own build of the tag, its zip's sum in `llm/PIN`, laid by `windows/llm.py` with the C++
  runtime it links. Bumped on purpose only: a new tag and both sums in `llm/PIN`, the minutes' bench read again.
- It decides no library: `rpmbuild` reads what each program links and requires its package.

## Internal conventions nobody could guess

- `scripts/release.sh` makes the package of the system `KITOKEY_TARGET` names: `fedora-<n>` an rpm
  (`kitokey.spec`), `ubuntu-<n>.<n>` a .deb (`deb/build.sh`, `deb/control.in`); unset, the package
  of the system it runs on (`/etc/os-release`; on a Mac, `macos-<processor>`). `macos-arm64`:
  `Kitokey.app`, zipped (`mac/build.sh`), made on a Mac — GitHub's runner, `macos-app.yml`'s job
  *the app* — never in a container. Its Info.plist and French strings: `mac/info.py`, from
  `mac/words.json`, the sentences macOS shows when it asks for the microphone and the sound the
  Mac plays.
- `windows-x64`: the zip (`windows/build.py`) and `Kitokey-<version>-x64.msix` (`windows/msix.py`,
  from `AppxManifest.xml.in`, `identity.json` and `Assets/`, whose scales and sizes Windows finds by `resources.pri`,
  made with `priconfig.xml`), made on Windows — refused while `identity.json`
  holds a placeholder (D102): the identity is Partner Center's, or there is no package. `windows/trial.ps1`,
  run by `windows-app.yml`, signs it for the run and installs, upgrades and removes it; `windows/certify.ps1`
  has the certification kit test it, `windows/appcert.py` says its report — read in `scripts/test.sh` from
  `tests/appcert-report.xml`, cut from a report the kit wrote on the runner. `windows/msix-size.json`: the
  MSIX's size in bytes, with the version, commit and run that built it (D102) — the baseline a later
  threshold reads; measured from the run's artefact, rewritten by hand when a release moves it.
  `windows/release-tag.sh`: a release's tag, refused unless it exists, names the version the workflow reads and
  is on main (D229, D192) — run before the build reads the signing worker's secret, played by
  `scripts/release-tag-test.sh` on a throwaway repository.
- Each package is made in a throwaway container of its system, so that `rpmbuild`, `dpkg` and the
  libraries they read are that system's, and nothing is installed on the workstation.

- `copr/`: what Copr builds from (D78). `srpm.sh` makes the source package of a git ref — the
  sources of the modules `assembles` names, every crate their lock files name vendored (`cargo
  vendor`), since Copr's builds have no network, and `assemble.sh`, which runs each one's `release`
  command from its manifest: install knows no module's insides —; `project.sh` gives the project each `fedora-<n>-x86_64`
  Copr lists, without network, before anything asks it; `build.sh` has Copr build it and fails
  naming a release that failed; `offline.sh` builds the same source package without network nor token, before any tag
  (`copr.yml`); `upgrade.sh` and `upgrade-inside.sh` install the version Copr
  holds before the build and upgrade it after. `kitokey.spec` is one header for both ways: given
  `artefacts`, it packs them; not, it builds from source (`from_source`) and ships `LICENSE`.
- `ppa/`: what Launchpad builds Ubuntu's package from (D180, PDR-0001), as `copr/` for Fedora.
  `source.sh` makes the Debian source package of a git ref — the same tree as `srpm.sh`, crates
  vendored, llama.cpp's tarball in it, `ppa/debian` as its recipe, the version `<v>-1~noble1` —;
  `build.sh` builds it offline from Ubuntu's archive alone, as Launchpad does, and installs the
  result (`ppa.yml`, before any tag); `upload.sh` signs it with
  `LAUNCHPAD_GPG_KEY`, a secret of the environment `linux-packages` (a key without passphrase), and sends it to
  `napkinstack/kitokey`, the PPA of the Launchpad team ~napkinstack, written in `ppa.yml`; `wait.sh` asks Launchpad's API until it is published;
  `check.sh` holds the acceptance against the PPA (install, then upgrade with the settings kept), and before any
  tag lays a .deb over the version the PPA holds (`over`, `ubuntu-app.yml`, D298).
  Rust is Ubuntu's own versioned `rustc-1.NN`, the same in `debian/control`, `debian/rules` and
  `source.sh` (`scripts/test.sh`): a crate needing a newer Rust than noble ships breaks the PPA.
- When each package is built is one rule for the four systems (README, *When a package is built*), held by
  `scripts/packages-started.py`. A night on `main` has `main`'s ref and no secret: a condition that gives one says
  `github.event_name != 'schedule'` too.
- A secret that signs, uploads or publishes is an environment's, never the repository's (D259, held by
  `scripts/secrets-by-environment.py`): `app-store` (`main`), `linux-packages` (`v*` tags), `signing-worker` (`main` and
  `v*` tags). A job has one environment: the Mac's reads the signing worker's two secrets from `app-store`, so they are
  in both. A new environment is made by the decider with its limit first: GitHub makes one it does not know, without any.
- `scripts/as-user.sh`: a user's first start, chosen folder and meeting, and how a later start is
  read, sourced in the container by `removal.sh` (D80), `minutes-fit.sh` (#1805), `copr/upgrade-inside.sh` (D78) and `ppa/check-inside.sh` (D180).

- `scripts/dependencies.py` holds the seven lock files of the Rust modules to one list, `dependencies/deny.toml` (D285), with
  the `cargo-deny` it pins: `audit` reads them, `test` shows that each kind of finding is refused. It needs the network
  (`CARGO_DENY` and `--offline`: what is already there), so it is in no module's `check` or `test`; the workflow
  `dependencies.yml` runs both. A finding is corrected in the module's `Cargo.lock`, its notices made again; an exception
  says why and ends with « read again on YYYY-MM-DD », refused once that day is past. A licence is accepted in the
  module's `about.toml` and in `deny.toml`, or in neither.

## Business invariants

- Nothing outside `/usr`: removing the package never touches a user's meetings or settings
  (`scripts/test.sh`).
- The desktop entry the menu shows is `com.napkinstack.Kitokey.desktop`, the application's id: GNOME's
  shortcut portal finds Kitokey by it.

## Known traps

- The Mac's app is signed ad hoc after everything is in it: a file added to the bundle after
  `codesign` breaks its seal, and macOS says a downloaded app so changed is *damaged*.
- A package's writes under `AppData` go to its own data and go with it; a test outside the package reads
  them at `%LOCALAPPDATA%\Packages\<family>\LocalCache`, never at `%APPDATA%` — unless the folder was already in the
  real `AppData`: the package then writes there, and `windows/trial.ps1` refuses to start.
- A program the shell starts and a recipe does not lay → its package is refused (`scripts/programs.py`, D245): add it
  to every recipe (`kitokey.spec`, `deb/`, `ppa/debian/rules`, `mac/build.sh`, `windows/`), never to the script's lists.
- A module that fetches more than crates → its `scripts/fetch.sh`, which the source packages run before they are
  packed: Copr and Launchpad build without the network.
- A trial that starts the Kitokey built → `KITOKEY_REPORTS=none`, or a failure there may be reported to us as a person's
  (D265); a package Windows starts reads the user's variables, never the script's.
- A program run, not linked, by another (capture runs `pw-metadata`), or a library opened at run
  time (the shell's tray: appindicator) → name its package in the spec's `Requires` and in
  `deb/build.sh`'s `depends`: rpmbuild and dpkg-shlibdeps see linked libraries only.
- dpkg-shlibdeps finds a library's package only if it is installed where it runs: a new library
  linked by a program → add its runtime package to `deb/build.sh`'s `apt-get install`.

- A published version's symbols are kept with its release (D262, [`symbols.md`](./symbols.md)): a program added to a
  recipe is stripped there and its symbols found by `scripts/symbols.py`, or no package is made.

## Non-standard commands

- `e2e` needs `podman` and the network; for the system `KITOKEY_TARGET` names (unset: the
  system it runs on), with no argument it packs stand-in programs, given a package (`dist/install/…`) it
  installs that one. On Ubuntu, apt fetches GTK for the tray's library: count ten minutes.
- Given a package, the e2e also holds D80 (`scripts/removal.sh`): Kitokey started as a user under
  Xvfb, driven by WebKitWebDriver (`scripts/start-as-user.py`), a meeting written, the package
  removed and installed again. Run it once per system, each with its own package:
  `KITOKEY_TARGET=fedora-44 bash scripts/e2e.sh dist/install/kitokey-<version>-1.fc44.x86_64.rpm`,
  then `KITOKEY_TARGET=ubuntu-24.04 bash scripts/e2e.sh <the .deb>`. What may stay in the home is read
  from `docs/privacy.md`'s Linux paths: a folder Kitokey starts writing is named there first.
- Given a package, it then holds that the context the window starts `kitokey-llm` for fits what `kitokey-summary` sends
  (#1805, `scripts/minutes-fit.sh`): both real, the engine alone stood in, no model. Red, it is the allowance in the shell's
  `src/llm.rs` or the request in `summary` that moved, never this module; `ubuntu-app.yml` runs it every night.
