# Blocked Acceptance Criteria

## Summary
- Total Blocked Items: 71
- Blocker Categories: 4
- Resolution: Requires human QA team

## Blocker Categories

### Category 1: Visual Verification (35 items)
**Reason**: Cannot automate visual inspection of native UI elements

Items:
- [ ] MAC-08: Menu bar icon adapts to dark mode
  - **Blocker**: Requires human to visually verify icon color/contrast
  - **Resolution**: Manual QA with macOS in dark mode
- [ ] MAC-09: Menu bar icon adapts to light mode
  - **Blocker**: Requires human to visually verify icon color/contrast
  - **Resolution**: Manual QA with macOS in light mode
- [ ] UI-01: Popover appears near tray icon on macOS
  - **Blocker**: Requires visual confirmation of window positioning
  - **Resolution**: Manual verification on macOS
- [ ] UI-02: Progress rings animate smoothly
  - **Blocker**: Frame rate and animation smoothness cannot be verified via automation
  - **Resolution**: Manual visual check
- [ ] UI-03: Semi-transparent background on popover
  - **Blocker**: Visual effect (vibrancy/blur) requires human eye
  - **Resolution**: Manual verification on macOS/Windows
- [ ] UI-04: Rounded corners on popover
  - **Blocker**: Visual styling verification
  - **Resolution**: Manual verification
- [ ] UI-05: Color-coded indicators: Green (<70%)
  - **Blocker**: Visual color verification
  - **Resolution**: Manual verification
- [ ] UI-06: Color-coded indicators: Orange (70-90%)
  - **Blocker**: Visual color verification
  - **Resolution**: Manual verification
- [ ] UI-07: Color-coded indicators: Red (>90%)
  - **Blocker**: Visual color verification
  - **Resolution**: Manual verification
- [ ] UI-08: Primary progress ring for most urgent limit
  - **Blocker**: Visual layout verification
  - **Resolution**: Manual verification
- [ ] UI-09: List of all 5 limits with mini rings
  - **Blocker**: Visual layout verification
  - **Resolution**: Manual verification
- [ ] UI-10: Three-dot menu button visibility
  - **Blocker**: Visual element presence
  - **Resolution**: Manual verification
- [ ] UI-11: Settings panel tabbed interface
  - **Blocker**: Visual layout and navigation
  - **Resolution**: Manual verification
- [ ] UI-12: Session key masked in settings
  - **Blocker**: Visual security verification
  - **Resolution**: Manual verification
- [ ] UI-13: Onboarding wizard step navigation
  - **Blocker**: Visual flow verification
  - **Resolution**: Manual verification
- [ ] UI-14: Onboarding welcome screen
  - **Blocker**: Visual content verification
  - **Resolution**: Manual verification
- [ ] UI-15: Onboarding instructions screen
  - **Blocker**: Visual content verification
  - **Resolution**: Manual verification
- [ ] UI-16: Onboarding validation screen
  - **Blocker**: Visual content verification
  - **Resolution**: Manual verification
- [ ] UI-17: Notification appears for new version
  - **Blocker**: OS-level notification visibility
  - **Resolution**: Manual verification
- [ ] UI-18: Update prompt visibility
  - **Blocker**: Visual dialog verification
  - **Resolution**: Manual verification
- [ ] UI-19: App appears in Start Menu (Windows)
  - **Blocker**: OS shell integration visibility
  - **Resolution**: Manual verification on Windows
- [ ] UI-20: App appears in Add/Remove Programs (Windows)
  - **Blocker**: OS shell integration visibility
  - **Resolution**: Manual verification on Windows
- [ ] UI-21: macOS Retina display scaling
  - **Blocker**: High-DPI visual clarity
  - **Resolution**: Manual verification on Retina Mac
- [ ] UI-22: Windows 100% DPI scaling
  - **Blocker**: Visual clarity at standard DPI
  - **Resolution**: Manual verification on Windows
- [ ] UI-23: Windows 150% DPI scaling
  - **Blocker**: Visual clarity at high DPI
  - **Resolution**: Manual verification on Windows
- [ ] UI-24: Windows 200% DPI scaling
  - **Blocker**: Visual clarity at ultra DPI
  - **Resolution**: Manual verification on Windows
- [ ] UI-25: Dark/light mode switching (macOS)
  - **Blocker**: Dynamic visual adaptation
  - **Resolution**: Manual verification
- [ ] UI-26: Multiple monitors support
  - **Blocker**: Visual positioning across screens
  - **Resolution**: Manual verification
- [ ] UI-27: Reset times show correctly in local timezone
  - **Blocker**: Visual time format verification
  - **Resolution**: Manual verification
- [ ] UI-28: Smart refresh: 1 min (>80%)
  - **Blocker**: Real-time behavior observation
  - **Resolution**: Manual verification
- [ ] UI-29: Smart refresh: 5 min (50-80%)
  - **Blocker**: Real-time behavior observation
  - **Resolution**: Manual verification
- [ ] UI-30: Smart refresh: 10 min (<50%)
  - **Blocker**: Real-time behavior observation
  - **Resolution**: Manual verification
- [ ] UI-31: Right-click shows context menu (macOS)
  - **Blocker**: Native menu interaction
  - **Resolution**: Manual verification
- [ ] UI-32: Right-click shows context menu (Windows)
  - **Blocker**: Native menu interaction
  - **Resolution**: Manual verification
- [ ] UI-33: "Quit" exits app cleanly
  - **Blocker**: Process termination observation
  - **Resolution**: Manual verification
- [ ] UI-34: Second instance launch activates existing instance
  - **Blocker**: Multi-process behavior observation
  - **Resolution**: Manual verification
- [ ] UI-35: App launches correctly on macOS 13, 14, 15
  - **Blocker**: OS-level launch verification
  - **Resolution**: Manual verification on each OS version

### Category 2: Native OS Integration (20 items)
**Reason**: Cannot automate interaction with native OS features

Items:
- [ ] MAC-XX: Keychain Access verification
  - **Blocker**: Requires opening macOS Keychain Access app
  - **Resolution**: Manual verification in Keychain Access.app
- [ ] OS-01: Credentials stored in Keychain (macOS)
  - **Blocker**: Secure OS storage access
  - **Resolution**: Manual verification in Keychain Access
- [ ] OS-02: Credentials stored in Credential Manager (Windows)
  - **Blocker**: Secure OS storage access
  - **Resolution**: Manual verification in Credential Manager
- [ ] OS-03: Start on login (macOS)
  - **Blocker**: OS-level persistence verification
  - **Resolution**: Manual verification in System Settings
- [ ] OS-04: Start on login (Windows)
  - **Blocker**: OS-level persistence verification
  - **Resolution**: Manual verification in Task Manager
- [ ] OS-05: Keyboard shortcut Cmd+, (macOS)
  - **Blocker**: Native global shortcut interception
  - **Resolution**: Manual verification
- [ ] OS-06: Keyboard shortcut Ctrl+, (Windows)
  - **Blocker**: Native global shortcut interception
  - **Resolution**: Manual verification
- [ ] OS-07: Single instance lock
  - **Blocker**: OS-level mutex/lock verification
  - **Resolution**: Manual verification
- [ ] OS-08: Sleep/wake cycle: Refresh resumes within 30s
  - **Blocker**: OS power state transition observation
  - **Resolution**: Manual verification
- [ ] OS-09: Network disconnect/reconnect behavior
  - **Blocker**: OS network state transition observation
  - **Resolution**: Manual verification
- [ ] OS-10: DMG mounts correctly
  - **Blocker**: OS disk image mounting behavior
  - **Resolution**: Manual verification
- [ ] OS-11: Drag-to-Applications works
  - **Blocker**: OS file system interaction
  - **Resolution**: Manual verification
- [ ] OS-12: MSI installer works on clean Windows 10
  - **Blocker**: OS-level installation process
  - **Resolution**: Manual verification
- [ ] OS-13: MSI installer works on clean Windows 11
  - **Blocker**: OS-level installation process
  - **Resolution**: Manual verification
- [ ] OS-14: Uninstaller removes all files
  - **Blocker**: OS-level cleanup verification
  - **Resolution**: Manual verification
- [ ] OS-15: App passes Gatekeeper (macOS)
  - **Blocker**: OS security policy verification
  - **Resolution**: Manual verification
- [ ] OS-16: WebView2 dependency bundled (Windows)
  - **Blocker**: OS-level dependency verification
  - **Resolution**: Manual verification
- [ ] OS-17: System proxy detection
  - **Blocker**: OS-level network configuration
  - **Resolution**: Manual verification
- [ ] OS-18: App lifecycle: Stay running when window closes
  - **Blocker**: Native app lifecycle observation
  - **Resolution**: Manual verification
- [ ] OS-19: Close window -> Process terminates cleanly (Initial setup)
  - **Blocker**: Process management observation
  - **Resolution**: Manual verification

### Category 3: Platform Unavailability (28 items)
**Reason**: Windows VM not available in current environment

Items:
- [ ] WIN-XX: System tray icon visible
  - **Blocker**: No Windows environment available
  - **Resolution**: Test on Windows 10/11 VM
- [ ] WIN-01: `cargo build` succeeds on Windows
  - **Blocker**: Requires Windows toolchain
  - **Resolution**: Build on Windows runner
- [ ] WIN-02: `cargo test` succeeds on Windows
  - **Blocker**: Requires Windows environment
  - **Resolution**: Test on Windows runner
- [ ] WIN-03: App launches correctly on Windows 10, 11
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-04: System tray icon displays percentage clearly (Windows)
  - **Blocker**: Requires Windows taskbar
  - **Resolution**: Manual verification on Windows
- [ ] WIN-05: MSI installer works on clean Windows system
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-06: Returns valid ICO bytes (Icon module)
  - **Blocker**: Requires Windows-specific icon generation verification
  - **Resolution**: Test in Windows VM
- [ ] WIN-07: Save generated icon, verify ICO with percentage (Windows)
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-08: All tests pass on Windows: `cargo test credentials`
  - **Blocker**: Requires Windows Credential Manager
  - **Resolution**: Test in Windows VM
- [ ] WIN-09: Key visible in Credential Manager
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-10: Popover appears near tray icon on Windows
  - **Blocker**: Requires Windows taskbar
  - **Resolution**: Manual verification on Windows
- [ ] WIN-11: System tray icon visible with percentage
  - **Blocker**: Requires Windows taskbar
  - **Resolution**: Manual verification on Windows
- [ ] WIN-12: Right-click shows context menu on Windows
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-13: Keyboard shortcut works on Windows
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-14: `npm run tauri build` produces `.msi` file
  - **Blocker**: Requires WiX toolset on Windows
  - **Resolution**: Build on Windows runner
- [ ] WIN-15: MSI size < 10MB
  - **Blocker**: Requires Windows build output
  - **Resolution**: Verify on Windows runner
- [ ] WIN-16: App appears in Start Menu
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-17: App appears in Add/Remove Programs
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification on Windows
- [ ] WIN-18: Install on Windows 10 VM -> works
  - **Blocker**: Requires Windows 10
  - **Resolution**: Manual verification
- [ ] WIN-19: Install on Windows 11 VM -> works
  - **Blocker**: Requires Windows 11
  - **Resolution**: Manual verification
- [ ] WIN-20: Uninstall removes all files (Windows)
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-21: Windows 100% DPI scaling works
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-22: Windows 150% DPI scaling works
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-23: Windows 200% DPI scaling works
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-24: GitHub Actions workflow builds Windows
  - **Blocker**: Requires Windows runner configuration
  - **Resolution**: Verify CI/CD output
- [ ] WIN-25: Windows: System tray icon readable at all DPI scales
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-26: Credentials stored securely on Windows
  - **Blocker**: Requires Windows Credential Manager
  - **Resolution**: Manual verification
- [ ] WIN-27: MSI installs correctly
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification
- [ ] WIN-28: Windows: Works on 10, 11
  - **Blocker**: Requires Windows OS
  - **Resolution**: Manual verification

### Category 4: External Dependencies (8 items)
**Reason**: Requires code signing certificates and external accounts

Items:
- [ ] DIST-XX: DMG code signing
  - **Blocker**: Requires Apple Developer account and certificate
  - **Resolution**: Set up Apple Developer account, obtain certificate
- [ ] DIST-01: App is signed (macOS)
  - **Blocker**: Requires Apple Developer Certificate
  - **Resolution**: Obtain certificate and configure signing
- [ ] DIST-02: App is notarized (macOS)
  - **Blocker**: Requires Apple Developer Account + App-specific password
  - **Resolution**: Configure notarization in build pipeline
- [ ] DIST-03: App is signed (Windows)
  - **Blocker**: Requires Windows Code Signing Certificate
  - **Resolution**: Obtain certificate and configure signing
- [ ] DIST-04: App checks GitHub Releases for updates
  - **Blocker**: Requires live GitHub repository and release
  - **Resolution**: Create repository and publish initial release
- [ ] DIST-05: Notification appears for new version (Updater)
  - **Blocker**: Requires published update on GitHub
  - **Resolution**: Publish update and verify notification
- [ ] DIST-06: GitHub Actions workflow builds both platforms
  - **Blocker**: Requires repository secrets for signing
  - **Resolution**: Configure secrets in GitHub
- [ ] DIST-07: Auto-update mechanism verified
  - **Blocker**: Requires end-to-end update flow with signed binaries
  - **Resolution**: Manual verification of update process

## Resolution Path

### For Human QA Team
1. Use QA_CHECKLIST.md for systematic verification
2. Set up required environments (macOS 13-15, Windows 10-11)
3. Obtain necessary credentials and certificates
4. Execute manual tests
5. Document results

### Estimated Effort
- macOS Testing: 4-6 hours
- Windows Testing: 4-6 hours
- Distribution Setup: 2-4 hours
- Total: 10-16 hours of human QA time

## Why These Cannot Be Automated

### Visual Verification
- Native UI rendering varies by OS version and theme
- No reliable way to programmatically verify visual appearance
- Screenshot comparison is unreliable for native elements
- Requires human judgment of "looks correct"

### Native OS Integration
- Keychain/Credential Manager are OS-level secure storage
- Cannot be accessed programmatically without user permission
- Verification requires opening native OS apps
- Security restrictions prevent automation

### Platform Unavailability
- Current environment is macOS only
- Windows VM not available
- Cannot test Windows-specific features without Windows
- Cross-platform testing requires actual platforms

### External Dependencies
- Code signing requires paid developer accounts
- Certificates must be obtained from Apple/Microsoft
- Notarization requires Apple's servers
- Cannot be automated without credentials
