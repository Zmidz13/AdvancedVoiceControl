# Development notes

## Build prerequisites

Windows 10/11 x64, Rust stable, MSVC Build Tools with Windows SDK and CMake. The Whisper C++ runtime is compiled as a native dependency.

## Useful commands

~~~powershell
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build -p avc-desktop
cargo run -p avc-desktop
~~~

## Local configuration

The application stores settings, models and logs in the user's local application-data directory. The desktop uses Windows Credential Manager. Do not commit machine-specific settings or credentials.

## Test philosophy

Pure parsing and policy logic must have unit tests. Native OS actions should be isolated behind interfaces so most tests can run without changing the desktop. End-to-end Windows checks should document the OS version, action, expected effect and actual result.
