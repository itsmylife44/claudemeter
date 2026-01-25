# Manual QA Checklist - Usage4Claude

## Overview
- **Purpose**: This document provides a comprehensive set of manual verification steps to ensure the cross-platform Usage4Claude application meets all acceptance criteria that cannot be fully automated.
- **Prerequisites**:
    - macOS 13+ (Ventura, Sonoma, or Sequoia)
    - Windows 10 or 11
    - Valid Claude.ai session key
    - Internet connection
- **How to use**: Follow the steps for each item and mark the checkbox once verified. Record any failures in the "Results" section of the sign-off.

---

## macOS Testing (35 items)

### App Launch & Basic Functionality
- [ ] **MAC-01: App Launch**
    - **Steps**: Launch the app from the Applications folder or via `npm run tauri dev`.
    - **Expected**: App launches without errors; icon appears in the menu bar.
- [ ] **MAC-02: Window Appearance**
    - **Steps**: Click the menu bar icon.
    - **Expected**: Popover window appears near the icon.
- [ ] **MAC-03: Process Termination**
    - **Steps**: Select "Quit" from the context menu.
    - **Expected**: App process terminates cleanly; icon disappears from the menu bar.
- [ ] **MAC-04: Single Instance Lock**
    - **Steps**: Attempt to launch a second instance of the app while one is already running.
    - **Expected**: Second instance does not launch; existing instance is activated/focused.
- [ ] **MAC-05: Network Disconnect Handling**
    - **Steps**: Disable Wi-Fi/Ethernet while the app is running.
    - **Expected**: App displays a graceful error state or "Offline" indicator; does not crash.
- [ ] **MAC-06: Network Reconnect Recovery**
    - **Steps**: Re-enable internet connection.
    - **Expected**: App resumes data fetching within 30 seconds.
- [ ] **MAC-07: Sleep/Wake Cycle**
    - **Steps**: Put Mac to sleep for 1 minute, then wake.
    - **Expected**: App refreshes usage data within 30 seconds of waking.

### Menu Bar Icon
- [ ] **MAC-08: Dark Mode Adaptation**
    - **Steps**: Switch macOS to Dark Mode.
    - **Expected**: Menu bar icon remains clearly visible (white/template).
- [ ] **MAC-09: Light Mode Adaptation**
    - **Steps**: Switch macOS to Light Mode.
    - **Expected**: Menu bar icon remains clearly visible (black/template).
- [ ] **MAC-10: Icon Transparency**
    - **Steps**: Inspect the icon against different wallpapers.
    - **Expected**: Icon background is transparent (no white box).
- [ ] **MAC-11: Percentage Display**
    - **Steps**: Observe the icon when usage data is loaded.
    - **Expected**: Percentage number is legible in the menu bar.
- [ ] **MAC-12: Color Coding - Green**
    - **Steps**: Use an account with <70% usage.
    - **Expected**: Icon indicator is Green.
- [ ] **MAC-13: Color Coding - Orange**
    - **Steps**: Use an account with 70-90% usage.
    - **Expected**: Icon indicator is Orange.
- [ ] **MAC-14: Color Coding - Red**
    - **Steps**: Use an account with >90% usage.
    - **Expected**: Icon indicator is Red.

### Popover UI
- [ ] **MAC-15: Positioning**
    - **Steps**: Click the menu bar icon.
    - **Expected**: Popover is centered horizontally relative to the icon.
- [ ] **MAC-16: Progress Rings Animation**
    - **Steps**: Open the popover.
    - **Expected**: Rings animate from 0 to the current percentage smoothly.
- [ ] **MAC-17: Primary Ring Display**
    - **Steps**: View the large central ring.
    - **Expected**: Displays the most urgent (highest percentage) limit.
- [ ] **MAC-18: Limit List (5 Items)**
    - **Steps**: View the list below the primary ring.
    - **Expected**: All 5 limits (5-hour, 7-day, Extra, Opus, Sonnet) are visible.
- [ ] **MAC-19: Reset Time Formatting**
    - **Steps**: Check the "Resets in..." text for each limit.
    - **Expected**: Time is displayed in local timezone and human-readable format.
- [ ] **MAC-20: Visual Polish - Corners**
    - **Steps**: Inspect popover edges.
    - **Expected**: Corners are rounded to match macOS system style.
- [ ] **MAC-21: Visual Polish - Blur**
    - **Steps**: Inspect popover background.
    - **Expected**: Background has a semi-transparent/vibrant blur effect.

### Settings
- [ ] **MAC-22: Keyboard Shortcut (Cmd+,)**
    - **Steps**: Press `Cmd + ,` while the app is focused.
    - **Expected**: Settings window opens.
- [ ] **MAC-23: Persistence**
    - **Steps**: Change "Refresh Interval", quit app, and relaunch.
    - **Expected**: Setting remains at the new value.
- [ ] **MAC-24: Start on Login**
    - **Steps**: Toggle "Start on Login" in Settings, then check System Settings -> General -> Login Items.
    - **Expected**: App appears/disappears from the login items list.
- [ ] **MAC-25: Credential Masking**
    - **Steps**: View the Session Key in Settings -> Authentication.
    - **Expected**: Key is masked (e.g., `sk-ant-sid...••••`).
- [ ] **MAC-26: Credential Update**
    - **Steps**: Enter a new session key and save.
    - **Expected**: App immediately attempts to refresh data with the new key.
- [ ] **MAC-27: Credential Deletion**
    - **Steps**: Click "Clear Session Key".
    - **Expected**: Key is removed from Keychain; app returns to onboarding state.
- [ ] **MAC-28: About Tab Links**
    - **Steps**: Click the GitHub link in the About tab.
    - **Expected**: Default browser opens the repository page.

### Onboarding
- [ ] **MAC-29: First Launch Flow**
    - **Steps**: Launch app with no stored credentials.
    - **Expected**: Onboarding wizard appears automatically.
- [ ] **MAC-30: Step Navigation**
    - **Steps**: Click "Next" and "Back" in the wizard.
    - **Expected**: Navigation is smooth; state is preserved between steps.
- [ ] **MAC-31: Validation - Success**
    - **Steps**: Enter a valid session key.
    - **Expected**: Wizard proceeds to the "Success" screen and shows the Organization name.
- [ ] **MAC-32: Validation - Failure**
    - **Steps**: Enter an invalid/expired session key.
    - **Expected**: Error message is displayed; user cannot proceed.
- [ ] **MAC-33: Instructions Clarity**
    - **Steps**: Read the session key extraction guide in the wizard.
    - **Expected**: Steps are clear and match the current Claude.ai UI.

### System Integration
- [ ] **MAC-34: Keychain Verification**
    - **Steps**: Open "Keychain Access" app and search for `usage4claude`.
    - **Expected**: Entry exists with the correct session key.
- [ ] **MAC-35: Multiple Monitors**
    - **Steps**: Move the menu bar to a secondary monitor and click the icon.
    - **Expected**: Popover appears correctly on the secondary monitor.

---

## Windows Testing (28 items)

### System Tray
- [ ] **WIN-01: Icon Visibility (100% DPI)**
    - **Steps**: Set Windows scaling to 100%.
    - **Expected**: Tray icon is sharp; percentage is legible.
- [ ] **WIN-02: Icon Visibility (150% DPI)**
    - **Steps**: Set Windows scaling to 150%.
    - **Expected**: Tray icon scales correctly; no blurriness.
- [ ] **WIN-03: Icon Visibility (200% DPI)**
    - **Steps**: Set Windows scaling to 200%.
    - **Expected**: Tray icon remains sharp and legible.
- [ ] **WIN-04: Context Menu**
    - **Steps**: Right-click the tray icon.
    - **Expected**: Menu appears with "Open", "Settings", "Refresh Now", and "Quit".
- [ ] **WIN-05: Left-Click Action**
    - **Steps**: Left-click the tray icon.
    - **Expected**: Popover window opens.
- [ ] **WIN-06: Color Coding**
    - **Steps**: Verify Green/Orange/Red colors in the tray icon.
    - **Expected**: Colors match the usage thresholds (<70%, 70-90%, >90%).

### Popover UI (Windows)
- [ ] **WIN-07: Positioning**
    - **Steps**: Click the tray icon.
    - **Expected**: Popover appears above the tray icon (bottom-right of screen).
- [ ] **WIN-08: Taskbar Handling**
    - **Steps**: Move the taskbar to the top or sides of the screen.
    - **Expected**: Popover still appears correctly relative to the tray icon.
- [ ] **WIN-09: Focus Loss**
    - **Steps**: Click outside the popover.
    - **Expected**: Popover closes automatically.

### Settings & Credentials
- [ ] **WIN-10: Keyboard Shortcut (Ctrl+,)**
    - **Steps**: Press `Ctrl + ,` while the app is focused.
    - **Expected**: Settings window opens.
- [ ] **WIN-11: Credential Manager Verification**
    - **Steps**: Open "Credential Manager" -> "Windows Credentials".
    - **Expected**: Entry for `usage4claude` exists.
- [ ] **WIN-12: Start on Login (Windows)**
    - **Steps**: Toggle "Start on Login" and check Task Manager -> Startup.
    - **Expected**: App status changes to Enabled/Disabled.

### Installer (MSI)
- [ ] **WIN-13: MSI Installation**
    - **Steps**: Run the `.msi` installer on a clean system.
    - **Expected**: Installation completes; app launches.
- [ ] **WIN-14: Start Menu Shortcut**
    - **Steps**: Search for "Usage4Claude" in the Start Menu.
    - **Expected**: App appears in results with the correct icon.
- [ ] **WIN-15: Installation Directory**
    - **Steps**: Check `C:\Program Files\Usage4Claude`.
    - **Expected**: App binaries and resources are present.
- [ ] **WIN-16: Uninstallation**
    - **Steps**: Uninstall via "Add or Remove Programs".
    - **Expected**: All files and shortcuts are removed; process terminates if running.
- [ ] **WIN-17: WebView2 Dependency**
    - **Steps**: Install on a system without WebView2 (if possible).
    - **Expected**: Installer prompts to download/install WebView2 bootstrapper.

### General Functionality (Windows)
- [ ] **WIN-18: App Launch**
- [ ] **WIN-19: Process Termination**
- [ ] **WIN-20: Single Instance Lock**
- [ ] **WIN-21: Network Disconnect**
- [ ] **WIN-22: Network Reconnect**
- [ ] **WIN-23: Sleep/Wake Recovery**
- [ ] **WIN-24: Progress Rings Animation**
- [ ] **WIN-25: Limit List (5 Items)**
- [ ] **WIN-26: Reset Time Formatting**
- [ ] **WIN-27: Onboarding Flow**
- [ ] **WIN-28: Validation Logic**

---

## Distribution Testing (8 items)

### macOS Distribution
- [ ] **DIST-01: DMG Creation**
    - **Steps**: Run `npm run tauri build` on macOS.
    - **Expected**: A `.dmg` file is generated in `src-tauri/target/release/bundle/dmg/`.
- [ ] **DIST-02: Universal Binary**
    - **Steps**: Run `file` command on the app binary inside the DMG.
    - **Expected**: Output shows both `x86_64` and `arm64` architectures.
- [ ] **DIST-03: Code Signing**
    - **Steps**: Run `codesign -vvv --deep --strict Usage4Claude.app`.
    - **Expected**: Output says "valid on disk" and "satisfies its Designated Requirement".
- [ ] **DIST-04: Notarization**
    - **Steps**: Launch the app on a Mac other than the build machine.
    - **Expected**: No "unidentified developer" warning; app opens directly.

### Windows Distribution
- [ ] **DIST-05: MSI Creation**
    - **Steps**: Run `npm run tauri build` on Windows.
    - **Expected**: An `.msi` file is generated in `src-tauri/target/release/bundle/msi/`.
- [ ] **DIST-06: MSI Size**
    - **Steps**: Check the file size of the generated MSI.
    - **Expected**: Size is less than 15MB.
- [ ] **DIST-07: Code Signing (Windows)**
    - **Steps**: Right-click MSI -> Properties -> Digital Signatures.
    - **Expected**: Signature is present and valid (if certificate was provided).

### Auto-Update
- [ ] **DIST-08: Update Notification**
    - **Steps**: Manually set app version to a lower number and launch.
    - **Expected**: App detects newer version on GitHub and shows an update prompt.

---

## Troubleshooting
- **App doesn't launch**: Check if another instance is running in Activity Monitor (macOS) or Task Manager (Windows).
- **Icon is invisible**: 
    - macOS: Ensure you aren't using a "hidden" menu bar area (e.g., on MacBook notches).
    - Windows: Check the "Hidden icons" arrow in the system tray.
- **Data not refreshing**: 
    - Verify your session key is still valid by logging into claude.ai in a browser.
    - Check internet connection.
- **Positioning is off**: Ensure you aren't using third-party window management tools that might interfere with Tauri's positioning.

---

## Sign-off
- **Tester Name**: ____________________
- **Date**: ____________________
- **Platform Tested**: [ ] macOS [ ] Windows
- **OS Version**: ____________________
- **Results Summary**:
    - Total Passed: ____ / 71
    - Total Failed: ____
    - Blockers: ______________________________________________________
