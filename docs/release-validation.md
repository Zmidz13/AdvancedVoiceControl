# Release validation checklist

This checklist is a maintenance procedure, not a report of passing tests. Historical results are in [qa.md](qa.md). Record the commit SHA, Windows version, architecture, toolchain, outcome and any skipped checks for each release.

## Automated checks

- [ ] Run `./scripts/check.ps1` (or `-Offline` with cached dependencies).
- [ ] Run `./scripts/check.ps1 -Release` for release artifacts.
- [ ] Review dependency advisories and license compatibility.
- [ ] Check that no secrets, recordings, model weights or personal data are staged.

## Native regression checks (disposable Windows environment)

- [ ] Verify push-to-talk release, emergency cancellation and no-model startup.
- [ ] With two harmless browser windows open, confirm that changing the active window during a pending action causes rejection rather than operating on the newly active window.
- [ ] Verify named tab selection, current-tab close and numbered button invocation with isolated browser profiles and unique test labels. Confirm that ambiguous labels or missing controls are rejected.
- [ ] Check keyboard-only navigation, text scaling and mixed-DPI display behavior; record which monitors and configurations were tested.
- [ ] Test real microphone input in PT-PT and EN without saving personal recordings.
- [ ] Check that declining image approval sends no image, and that changing provider or window cancels stale approvals using a loopback test service.
- [ ] Test installer and portable launch, upgrade and removal on a clean Windows environment. Verify SHA-256 checksums. Clearly label unsigned artifacts.

## Maintenance evidence

Use release notes, public issue triage, reproducible test logs (redacted), and genuine contributor feedback. Do not infer the number of users from downloads or claim unmeasured adoption. Keep the known limitations visible in the release notes.
