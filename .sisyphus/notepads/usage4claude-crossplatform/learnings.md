# Learnings: Usage4Claude Cross-Platform

## Session: ses_40f1a61d8ffe3MOYtlBJGMcHbs
Started: 2026-01-24T17:14:51.545Z

---

## Conventions

(To be populated during execution)

---

## Patterns Discovered

(To be populated during execution)

---

## Technical Notes

### Project Initialization
- Used `npm create tauri-app@latest` with Svelte + TypeScript template.
- SvelteKit template requires `svelte-kit sync` (or `npm run check`) to generate `.svelte-kit/tsconfig.json` which is extended by the root `tsconfig.json`. Without this, Vitest/ESBuild will fail with a `TSConfckParseError`.

### Testing Infrastructure
- Vitest configured with `jsdom` and `@testing-library/svelte`.
- Added `vitest-setup.ts` to include `@testing-library/jest-dom` matchers.
- Rust tests are ready via `cargo test`.

### Platform Abstraction
- Created `src-tauri/src/platform/` with `mod.rs`, `macos.rs`, and `windows.rs`.
- `mod.rs` uses conditional compilation `#[cfg(target_os = "...")]` to export platform-specific implementations.
- Integrated `platform` module into `lib.rs`.

### Icons
- Tauri v2 template provides a full set of icons including `.icns` (macOS) and `.ico` (Windows) by default.
