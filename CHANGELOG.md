# Changelog

## Unreleased

### Added

- activate sigmalvm engine module (2026-12-03, `231a74f`)
- Add CONTRIBUTING.md (2026-12-02, `7a0d450`)
- Add SECURITY.md (2026-12-02, `17db532`)
- Add docs directory (2026-12-02, `e562209`)
- Add CHANGELOG.md (2026-12-02, `62969ad`)
- enhance volume manager with real implementation (2026-11-30, `7e6a5af`)
- Add See Also links and fix tools-sigmaos.sh permissions (2026-11-29, `0f9f7fe`)
- Add missing component files (AGENTS.md, tools-sigmaos.sh, README) (2026-11-29, `e6be683`)
- Implement real CLI replacing thin scaffold entry point (2026-11-29, `46a50c3`)
- Add sigmalvm module (extracted from SigmaOS-system) (2026-11-21, `f3b3ae5`)
- Add .gitignore policy: *.md files moved to Wikis (2026-11-20, `b3ef7b4`)
- Add standard cargo test CI workflow (2026-11-16, `4a5f9f3`)
- Add README and LICENSE (2026-11-16, `fff0fd5`)
- Add volume-manager component domain model (2026-11-16, `6414616`)

### Fixed

- mutex poison recovery via into_inner (2026-12-08, `3f2a2bf`)
- replace phantom Component boilerplate in main.rs with compiling entry (2026-11-17, `43c0725`)

### Changed

- volume-manager: declare sigmalvm module (PV/VG/LV state model, 20 tests) (2026-12-09, `632a663`)
- Replace item-store scaffold with backend-dispatch CLI (2026-12-08, `d6ab265`)
- Write volume state atomically with owner-only permissions (2026-12-02, `a57968d`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `2ecbb55`)
- Initial wiki content for SigmaOS-SigmaOS-volume-manager component (2026-11-20, `fc12544`)
- Initial wiki content for SigmaOS-SigmaOS-volume-manager component (2026-11-20, `b708489`)
- Remove build artifacts and ignore target dir (2026-11-16, `74a69d5`)
