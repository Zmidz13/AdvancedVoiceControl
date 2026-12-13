# Windows alpha.4 QA

13 December 2026 on one Windows x64 machine. Formatting, strict Clippy and 55 default tests passed. Eight opt-in tests were excluded from the default run. Separate checks passed for the following paths.

| Check | Reproduction and limits |
|---|---|
| Portuguese speech | Run ./scripts/test-window-speech.ps1 with Microsoft Helia and the optional INESC-ID environment. Nine synthetic samples exercise close, minimize, maximize, restore, focus and confirmation. No personal recordings or real microphone measurements. |
| Windows | Run cargo test --offline -p avc-platform-windows exercise_window_actions -- --ignored. A disposable window verifies minimize, restore, maximize, confirmation and close. The read_playback_level test queries the audio endpoint without changing volume. |
| Brave | The isolated_brave test discovered the isolated page button, confirmed activation, checked its changed label, minimized and restored the window and then confirmed a normal close request. A separate local check selected a named tab whose accessible name included memory usage. |
| Provider | A loopback Chat Completions server returned minimize_window. Switching on AI-first and saving without restarting produced one request and the test window became minimized. No live paid generation. |
| Desktop | Reviewed provider settings and searched for janela with a dark palette at 125% scaling. The shortcut catalogue and locale tests check routing. Individual Office, media and application shortcuts have not all been tested in live applications. |

Use only a disposable Brave profile for isolated_brave. Open a local document titled AVC isolated QA 4719 with a button named Example that changes its label to Success when pressed. Set AVC_FIXTURE_BRAVE_PID to that profile's browser process ID. Keep the fixture in front as the test runs. It verifies both the process and title before interacting.

[Coverage and outstanding work](desktop-coverage.md)

## Previous alpha.3 baseline

13 December 2026 on one Windows x64 machine. Formatting and strict Clippy passed. The offline suite passed 42 tests with four opt-in cases excluded. Separate checks covered French and German pack downloads and the INESC-ID recognizer with synthetic Portuguese speech. The live DeepSeek catalogue populated the selector. No paid inference was tested. A loopback service requested a screenshot of AVC itself. Dismissal produced no image request. Approval sent one valid PNG. Repeat with a non-sensitive test window and local provider before testing any cloud configuration.

## Previous alpha.2 baseline

Local Windows x64 checks, 13 December 2026. Results describe one machine.

| Check | Evidence |
| --- | --- |
| Rust | Formatting, strict Clippy, 31 workspace tests and release build passed. |
| Speech | Both Tiny and Small transcribed “Please increase the volume. Volume up.” from English synthetic 16 kHz mono PCM. Test elapsed time including model load was about 7 and 56 seconds respectively. |
| Download | Tiny download test paused after receiving bytes, resumed and verified SHA-256. Small was fetched separately and hash checked. Base was not downloaded. |
| Audio | Opened the five-second level meter. Physical speech through the full push-to-talk pipeline still needs evaluation. |
| Interruption | Active wait and in-flight HTTP cancellation tests passed. The Stop button cleared a pending confirmation in the portable build. |
| Provider | Loopback mock Chat Completions exchange and temporary Windows credential round trip passed. No live vendor calls were certified. |
| Browser | Tested selection and closing with three local HTML fixtures in an isolated Chrome profile. The target X tab disappeared and ChatGPT remained selected. No live sites, extension matrix or other browsers tested. |
| UI | Inspected overview, activity, settings, meter, grid and [confirmation](images/confirm.png) at 125% scaling. Checked light and dark palettes. |
| Distribution | Per-user silent setup to a temporary directory, launch, uninstall, ZIP extraction, binary comparison and portable startup passed. No clean-machine or Windows 10 run. |
| Idle cost | Installed build with Small loaded used about 627 MiB working set and 1.95% of one logical CPU over 12 seconds on a 16-thread machine. |

## Opt-in tests

Run cargo test -p avc-desktop tiny_resume -- --ignored to fetch about 78 MB. For speech set AVC_TEST_MODEL to a GGML path and AVC_TEST_PCM to signed little-endian 16-bit mono raw audio at 16 kHz containing the English word “volume”. Run cargo test --release -p avc-speech speech_fixture -- --ignored --nocapture.

## Outstanding work

Test live provider models and Windows speech output, end-to-end Portuguese dictation, real-world foreground changes, grid clicks, mixed DPI displays, shutdown during downloads and signed upgrades. The grid targets coordinates and does not recognise controls. Settings require restart. The stop key targets tasks and capture, while the model downloader has its own pause button. Dynamic feedback and task history are session-local. No automatic updates or general screenshot-based planning are provided.
