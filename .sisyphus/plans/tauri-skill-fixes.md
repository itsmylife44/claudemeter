# Tauri Skill - Security & Quality Fixes

## Context

### Original Request
Apply Tauri Skill recommendations to fix minor issues found during project analysis.

### Analysis Summary
- **Clippy Warnings**: 3x `assert_eq!(_, true/false)` should use `assert!()`
- **unwrap() in Production**: 2x URL parsing in lib.rs could panic
- **cargo-audit**: Installed ✓

---

## Work Objectives

### Core Objective
Fix code quality issues identified by clippy and replace unsafe unwrap() calls.

### Concrete Deliverables
- Clean clippy output (0 warnings)
- Safe error handling for URL parsing
- Passing cargo audit

### Must NOT Have
- No new features
- No breaking changes

---

## TODOs

- [x] 1. Fix Clippy Warnings in settings/tests.rs

  **What to do**:
  - Change `assert_eq!(deserialized.start_on_login, true)` → `assert!(deserialized.start_on_login)`
  - Change `assert_eq!(deserialized.show_notifications, false)` → `assert!(!deserialized.show_notifications)`
  - Change `assert_eq!(deserialized.persistent_popover, true)` → `assert!(deserialized.persistent_popover)`

  **File**: `src-tauri/src/settings/tests.rs`
  
  **Lines to change**: 40, 42, 43

  **Acceptance Criteria**:
  - [ ] `cargo clippy --all-targets` shows 0 warnings
  - [ ] `cargo test settings` passes

  **Commit**: YES
  - Message: `fix(tests): use assert! for bool comparisons`

---

- [x] 2. Replace unwrap() with expect() in lib.rs

  **What to do**:
  - Line 131: Replace `.parse().unwrap()` with `.parse().expect("Invalid claude.ai URL")`
  - Line 143: Same fix for second occurrence

  **File**: `src-tauri/src/lib.rs`
  
  **Current code**:
  ```rust
  tauri::WebviewUrl::External("https://claude.ai/login".parse().unwrap()),
  ```
  
  **New code**:
  ```rust
  tauri::WebviewUrl::External("https://claude.ai/login".parse().expect("Invalid claude.ai URL")),
  ```

  **Acceptance Criteria**:
  - [ ] `grep -r "unwrap()" src-tauri/src/*.rs | grep -v test` returns empty
  - [ ] `cargo build` succeeds
  - [ ] App still opens login window correctly

  **Commit**: YES
  - Message: `fix(security): replace unwrap with expect for URL parsing`

---

- [ ] 3. Run cargo audit

  **What to do**:
  - Run `cargo audit` in src-tauri/
  - Review any vulnerabilities found
  - Update dependencies if critical issues found

  **Acceptance Criteria**:
  - [ ] `cargo audit` runs without critical vulnerabilities
  - [ ] Document any advisories in commit message

  **Commit**: YES (if deps updated)
  - Message: `fix(deps): address security advisories`

---

## Verification

```bash
cd src-tauri
cargo clippy --all-targets -- -D warnings
cargo test
cargo audit
```

## Success Criteria
- [ ] 0 clippy warnings
- [ ] All tests pass
- [ ] No critical security advisories
