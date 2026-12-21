# Packaging and rollback

## Desktop ZIP

Start in a clean checkout of a tested revision with Node 26.15.1, Python 3 and Rust 1.100.1. Build separately on each target OS and CPU. Use a short Windows Cargo target path as shown in the README. The package script finds the exact Cargo artifact, resolves notices from the locked platform graph offline after the build, and records the revision, modified-worktree flag and host triple. It refuses to replace an existing ZIP. Never publish a modified-worktree build.

```sh
python3 -B scripts/package_desktop.py target/deliveries/sitterlight.zip
python3 -m zipfile -t target/deliveries/sitterlight.zip
python3 -m zipfile -l target/deliveries/sitterlight.zip
```

Use `py -3` on Windows. Extract the archive into an empty directory. On macOS and Linux use `unzip` to retain executable permissions. Launch `./sitterlight` or `.\sitterlight.exe`. Confirm the build ID, open a copy of a fixture, make an edit, save to a new name and independently validate its GLB. Retain LICENSE, NOTICES.txt, Adwaita-OFL.txt, BUILD.txt and DESKTOP.md beside the binary. The packages are unsigned, with no automatic updates or installers.

## Evidence and publication

Only publish an authorized release from the exact tested revision. Record OS, architecture, toolchain, source revision and artifact checksums. Use `sha256sum`, `shasum -a 256` or PowerShell `Get-FileHash -Algorithm SHA256`. Attach the verified archives and checksums to a draft release. Review the downloads and notices before making it public. Keep symbols, test data, personal projects, credentials and private measurements out of distribution archives.

Android CI retains a debug APK. The iOS job uses an unsigned Simulator build. Neither is a signed store release. [Mobile verification](mobile.md) lists prerequisites and limitations. [Pages deployment](web.md) publishes only the tested static artifact on main. [Private sync](service.md) is deployed separately and requires its own protected backups.

For a desktop rollback, close the app and extract a previously verified package into a different directory. Keep all newer projects and open the preserved originals in the older build. To roll the site back, revert the offending change through a tested PR to main. Keep user storage intact. Offline devices see the replacement after they reconnect and activate the new worker. Check that the selected reader can open the latest document version before a rollback.

## Hosted desktop packages

Each successful Desktop matrix job attaches an unsigned ZIP to its own Actions run. Find the run for the requested revision under **Actions → Desktop**. Select the artifact beginning with `desktop-` and the runner OS and architecture. Extract the inner ZIP as described above. For a pull request, the checkout revision in BUILD.txt is the tested merge commit. For a push to main it is the push commit. Prefer main artifacts. Treat code and downloads from untrusted pull requests as untrusted.

Each job verifies archive integrity, the recorded revision, nonempty executable and dependency notices. Linux also launches the packaged executable through Xvfb, edits, saves, closes, reopens and exports. The macOS and Windows checks compile, test and package the app. They do not drive its window. Artifacts expire under repository retention settings. Publishing a signed release remains a separate decision.
