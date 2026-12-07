# Shakti Frame — source preview

Independent experimental Linux video editor fork of [Concat](https://github.com/jub0t/Concat), focusing on older Intel hardware, opt-in H.264 VA-API and native MCP automation. Not an official Concat build, and not affiliated with its maintainer.

**Development source only. No supported binary release.** The underlying V10 optimization code was tested locally on Intel HD 4000; this independently branded snapshot has not been compiled or runtime-qualified. Do not replace a working installation with it. Other platforms are not qualified.

![Shakti Frame icon](assets/shakti-frame/icon.svg)

## Development status

This first publication is a source-only preview under AGPL-3.0-or-later, not a stable release, supported installer, or claim of broad adoption. The branded build still needs compile and runtime qualification. The current development focus is older Intel Linux hardware; the existing underlying V10 prototype has locally measured hardware-assisted export and native MCP project creation. The comparison runs were not a controlled visual-quality benchmark.

The original project documentation and packaging references are retained for provenance; they may reference upstream builds, support channels, names and commercial terms. Do not run the original release workflows for this fork.

## Source provenance

- Upstream: Concat v0.2.13, AGPL-3.0-or-later, commit 0fab8e2f1faf861491b720300485034ef6e87ff5.
- Local optimization base: 78b801d8cff0759d5d0205c29b8c80d486599253.
- This snapshot preserves upstream source, licence, notices and attribution, and adds independent identity, isolated configuration namespace, disabled automatic release discovery and inactive upstream workflow references. Original engine and project-format names are retained where compatibility requires them. Upstream name and logo remain upstream marks, not this project’s branding.

Build prerequisites and source layout: [src/README.md](src/README.md). Use pinned Rust and FFmpeg 7+ development libraries; build in a separate test environment. See original [LICENSING.md](LICENSING.md), [LICENSE](LICENSE), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [TRADEMARK.md](TRADEMARK.md) and [UPSTREAM_README.md](UPSTREAM_README.md). No commercial licence is granted. No editor binaries are distributed. The original bundled fonts and ONNX model assets are retained with their third-party notices and licenses; other models are downloaded on demand by the original engine. Upstream workflows are retained as inactive reference material, not enabled for this fork.

## Validation evidence

See [Validation status](docs/VALIDATION.md) for the locally measured prototype results, isolated upstream regression tests, and remaining limitations. This preview is intended for technical review, not production deployment.
