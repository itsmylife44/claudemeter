## [2026-01-25] Architectural Decisions

### Decision: Upgrade validator to 0.20
**Context**: validator 0.18 depended on idna 0.5.0 with RUSTSEC-2024-0421
**Decision**: Upgrade to validator 0.20 which uses newer idna
**Rationale**: Fixes critical Punycode vulnerability
**Trade-offs**: None - backward compatible upgrade

### Decision: Accept GTK3 warnings
**Context**: 19 "unmaintained" warnings from Tauri's GTK3 dependencies
**Decision**: Accept warnings, do not attempt to fix
**Rationale**: 
- Transitive dependencies from Tauri framework
- No security vulnerabilities, only maintenance warnings
- Cannot fix without Tauri upstream changes
- macOS/Windows builds don't use GTK3
