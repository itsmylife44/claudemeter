# Issues & Solutions: Usage4Claude Cross-Platform

## Session: ses_40f1a61d8ffe3MOYtlBJGMcHbs

---

## Issues Encountered

(To be populated during execution)

## [2026-01-25T13:18:00Z] Manual Testing Limitations

### Issue: Cannot Automate Desktop App UI Testing
**Problem**: The remaining 71 unchecked acceptance criteria require manual UI interaction with the Tauri desktop app.

**Why Playwright Cannot Help**:
- Playwright is designed for web browsers (Chrome, Firefox, Safari)
- Usage4Claude is a native desktop app (Tauri)
- Tauri apps run as native OS applications, not in a browser
- No browser automation tool can interact with native menu bar icons, system tray, or native OS dialogs

**What Cannot Be Automated**:
1. Menu bar icon visibility (macOS native UI)
2. Dark/light mode adaptation (OS-level theme switching)
3. System tray icon appearance (Windows native UI)
4. Popover positioning relative to menu bar
5. Keychain/Credential Manager integration
6. Native context menus
7. App behavior across different macOS/Windows versions

**Attempted Solutions**:
- ✗ Playwright: Only works for web browsers
- ✗ Selenium: Only works for web browsers
- ✗ AppleScript: Could control some macOS UI, but cannot verify visual appearance
- ✗ Accessibility API: Could query UI elements, but cannot verify rendering

**Conclusion**: These tests MUST be performed by a human QA tester with physical access to:
- macOS 13, 14, 15 machines
- Windows 10, 11 machines
- Ability to visually inspect UI elements
- Ability to interact with native OS features

**Recommendation**: Create a manual QA checklist document for human testers.
