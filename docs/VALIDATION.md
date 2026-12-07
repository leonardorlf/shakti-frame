# Validation status — 2026-12-07

This is a source-only development preview. No binary installer is published and no claim of a fully qualified branded build is made.

## Underlying V10 optimization prototype

Test platform: Intel Core i5-3210M, Intel HD Graphics 4000, 16 GiB RAM, Linux. A 61.875-second 2560x1440 / 24 fps test timeline (1,485 frames) completed in approximately 150.17 seconds on the earlier GUI/software path, 68.35 seconds on the experimental VA-API worker path, and 79.24 seconds through native MCP. The output decoded successfully. These are separate local runs, not controlled equivalent-quality benchmarks or guaranteed performance. Hardware support, driver behavior and content complexity vary.

## Independent current-upstream review

The following isolated candidates were tested against the upstream 0.2.14 development snapshot ef21b1520bb72fd49f6db26191f80784f0ab491f, not against a published stable 0.2.14 release:

- Decoder policy regression: one targeted Rust test passed, preserving the existing VA-API policy when the experimental H.264 opt-in is disabled.
- Native H.264 VA-API encoder: one targeted hardware test passed, creating and decoding all 120 frames at 2560x1440 / 24 fps on the test machine. This does not establish support for HEVC, HDR or every VA-API device.
- API/MCP bitrate controls: one targeted API regression test passed, verifying default rate-control behavior and rejecting invalid targets. The independent candidate exposes the optional settings through MCP; full CI remains pending.

The patches have not been submitted or accepted by the original maintainer. Full CI and branded-build qualification remain outstanding.

## Publication security scope

The new source snapshot and its initial single-commit history were checked with Gitleaks 8.30.1; no findings were reported. The scanner does not prove absence of security vulnerabilities. Rust workspace metadata was resolved with the pinned toolchain without fetching dependencies. Upstream build/release workflows remain inactive. The original development backup remains private.
