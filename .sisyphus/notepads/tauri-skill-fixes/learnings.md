## [2026-01-25] Tauri Skill Fixes - Learnings

### Clippy Best Practices
- Use `assert!(bool)` instead of `assert_eq!(bool, true)`
- Use `assert!(!bool)` instead of `assert_eq!(bool, false)`
- Clippy lint: `clippy::bool_assert_comparison`

### Error Handling
- Replace `unwrap()` with `expect("message")` in production code
- Even for hardcoded values (like URLs), `expect()` provides better error messages
- Helps with debugging if assumptions are violated

### Dependency Security
- `cargo audit` identifies vulnerabilities in dependency tree
- Transitive dependencies (from Tauri) may have warnings we can't fix
- Focus on direct dependencies and critical vulnerabilities
- `validator 0.18` → `0.20` fixed RUSTSEC-2024-0421 (idna Punycode issue)

### Verification Commands
```bash
cargo clippy --all-targets -- -D warnings  # Enforce zero warnings
cargo test                                  # Run all tests
cargo audit                                 # Security audit
```

### Remaining Warnings (Acceptable)
- 19 warnings from GTK3 bindings (Tauri transitive deps)
- Cannot fix without upstream Tauri updates
- All are "unmaintained" warnings, not security vulnerabilities
