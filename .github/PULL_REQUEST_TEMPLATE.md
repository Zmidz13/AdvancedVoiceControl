## Summary

Describe the user-visible change and the problem it solves.

## Implementation

- 

## Validation

- [ ] cargo fmt --all -- --check
- [ ] cargo test --workspace --all-features
- [ ] cargo clippy --workspace --all-targets --all-features -- -D warnings
- [ ] Manual Windows validation (describe environment and steps)

## Safety and privacy

- [ ] No secrets, model weights, raw audio or personal data are included.
- [ ] Destructive or externally consequential actions have explicit safeguards.
- [ ] Unsupported behaviour fails explicitly; no simulated success.
- [ ] New network requests and data flows are documented.
