# Windows alpha.3 QA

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
