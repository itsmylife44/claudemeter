# AGENT.md - Usage4Claude

> **AI Agent Specification for Usage4Claude**  
> A cross-platform menu bar/system tray application for monitoring Claude AI usage quotas.

---

## 1. Project Overview

### What We're Building
Usage4Claude is a **cross-platform desktop application** (macOS + Windows) that monitors Claude AI usage quotas in real-time. It lives in the menu bar (macOS) or system tray (Windows) and displays usage data via a popover window with circular progress rings.

### Core Technology Stack
- **Frontend**: Svelte 5 + TypeScript + SvelteKit
- **Backend**: Rust + Tauri v2
- **Testing**: Vitest (frontend), cargo test (backend)
- **Distribution**: DMG (macOS), MSI (Windows)

### Key Constraints
- **Single unified codebase** for both platforms (no separate Mac/Windows projects)
- **Platform-native behaviors** (template icons on macOS, dynamic ICO on Windows)
- **Secure credential storage** (Keychain on macOS, Credential Manager on Windows)
- **Unofficial API** - Claude's internal API may change without notice

---

## 2. Commands

### Development
```bash
# Install dependencies
npm install

# Run in development mode (launches Tauri app)
npm run tauri dev

# Run frontend dev server only
npm run dev
```

### Testing
```bash
# Run all frontend tests (Vitest)
npm run test

# Run all Rust tests
cargo test

# Run specific Rust module tests
cargo test icon
cargo test credentials
cargo test api

# Type checking
npm run check
```

### Building
```bash
# Build for current platform
npm run tauri build

# Build frontend only
npm run build

# Preview production build
npm run preview
```

### Platform-Specific
```bash
# macOS: Build universal binary (Intel + Apple Silicon)
npm run tauri build -- --target universal-apple-darwin

# Windows: Build MSI installer
npm run tauri build -- --target x86_64-pc-windows-msvc
```

---

## 3. Project Structure

```
usage4claude/
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs              # Entry point
│   │   ├── lib.rs               # Library exports
│   │   ├── platform/            # Platform abstraction layer
│   │   │   ├── mod.rs
│   │   │   ├── macos.rs         # macOS-specific code
│   │   │   └── windows.rs       # Windows-specific code
│   │   ├── api/                 # Claude API client
│   │   │   ├── mod.rs
│   │   │   ├── types.rs         # API response models
│   │   │   └── client.rs        # HTTP client
│   │   ├── credentials/         # Secure credential storage
│   │   │   └── mod.rs
│   │   ├── icon/                # Platform-aware icon generation
│   │   │   └── mod.rs
│   │   ├── tray/                # System tray integration
│   │   │   └── mod.rs
│   │   ├── usage/               # Usage calculation logic
│   │   │   └── mod.rs
│   │   └── positioner/          # Window positioning
│   │       └── mod.rs
│   ├── Cargo.toml               # Rust dependencies
│   ├── tauri.conf.json          # Tauri configuration
│   └── icons/                   # App icons
│       ├── icon.icns            # macOS
│       ├── icon.ico             # Windows
│       └── *.png                # Source images
├── src/                         # Svelte frontend
│   ├── lib/
│   │   ├── components/          # Reusable components
│   │   │   ├── Popover.svelte
│   │   │   ├── ProgressRing.svelte
│   │   │   ├── LimitRow.svelte
│   │   │   └── __tests__/       # Component tests
│   │   └── types/               # TypeScript types
│   │       ├── usage.ts
│   │       └── settings.ts
│   ├── routes/                  # SvelteKit routes
│   │   ├── +layout.ts
│   │   ├── settings/
│   │   └── onboarding/
│   └── app.html
├── .sisyphus/                   # AI agent workspace
│   ├── plans/                   # Work plans
│   └── notepads/                # Accumulated knowledge
├── package.json
├── vite.config.js
├── vitest.config.ts
└── README.md
```

### Key Directories
- **`src-tauri/src/platform/`**: Platform-specific code using `#[cfg(target_os = "...")]`
- **`src/lib/components/`**: Svelte components with co-located tests
- **`.sisyphus/`**: AI agent workspace (plans, learnings, issues)

---

## 4. Code Style & Conventions

### Rust
```rust
// ✅ GOOD: Platform-specific code with cfg attributes
#[cfg(target_os = "macos")]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    // Template PNG - monochrome, let macOS handle dark/light
}

#[cfg(target_os = "windows")]
pub fn generate_icon(percentage: u8, color: IconColor) -> Vec<u8> {
    // ICO with percentage number rendered into the icon
}

// ✅ GOOD: Error handling with Result
pub fn store_session_key(key: &str) -> Result<(), KeyringError> {
    let entry = Entry::new("usage4claude", "session_key")?;
    entry.set_password(key)?;
    Ok(())
}

// ❌ BAD: Hardcoded platform assumptions
pub fn generate_icon(percentage: u8) -> Vec<u8> {
    // Assumes macOS template icon behavior everywhere
}
```

### TypeScript/Svelte
```typescript
// ✅ GOOD: Typed props with defaults
<script lang="ts">
  import type { UsageLimit } from '$lib/types/usage';
  
  interface Props {
    limit: UsageLimit;
    percentage: number;
    color?: 'green' | 'orange' | 'red';
  }
  
  let { limit, percentage, color = 'green' }: Props = $props();
</script>

// ✅ GOOD: Component tests with Testing Library
import { render, screen } from '@testing-library/svelte';
import { describe, it, expect } from 'vitest';
import ProgressRing from '../ProgressRing.svelte';

describe('ProgressRing', () => {
  it('renders with percentage', () => {
    render(ProgressRing, { percentage: 75, color: 'orange' });
    expect(screen.getByText('75%')).toBeInTheDocument();
  });
});
```

### Naming Conventions
- **Rust modules**: `snake_case` (e.g., `api_client.rs`)
- **Rust types**: `PascalCase` (e.g., `UsageResponse`)
- **Svelte components**: `PascalCase.svelte` (e.g., `ProgressRing.svelte`)
- **TypeScript files**: `camelCase.ts` (e.g., `usageCalculator.ts`)
- **Test files**: `*.test.ts` or `*_tests.rs`

---

## 5. Testing Strategy

### Test-Driven Development (TDD)
**Every implementation follows RED-GREEN-REFACTOR**:
1. **RED**: Write failing test first
2. **GREEN**: Implement minimum code to pass
3. **REFACTOR**: Clean up while keeping tests green

### Rust Tests
```bash
# Run all tests
cargo test

# Run specific module
cargo test icon
cargo test credentials::tests

# Run with output
cargo test -- --nocapture
```

**Example Test Structure**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_percentage_calculation() {
        let result = calculate_percentage(75.0, 100.0);
        assert_eq!(result, 75);
    }

    #[test]
    fn test_percentage_caps_at_100() {
        let result = calculate_percentage(150.0, 100.0);
        assert_eq!(result, 100);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_macos_icon_is_png() {
        let icon = generate_icon(50, IconColor::Green);
        assert!(icon.starts_with(&[0x89, 0x50, 0x4E, 0x47])); // PNG magic
    }
}
```

### Frontend Tests
```bash
# Run all Vitest tests
npm run test

# Run in watch mode
npm run test -- --watch

# Run specific test file
npm run test -- ProgressRing.test.ts
```

**Example Component Test**:
```typescript
import { render, screen } from '@testing-library/svelte';
import { describe, it, expect } from 'vitest';
import LimitRow from '../LimitRow.svelte';

describe('LimitRow', () => {
  it('displays all limit info', () => {
    const limit = {
      type: 'FiveHour',
      used: 75,
      total: 100,
      resetTime: '2025-01-25T15:00:00Z'
    };
    
    render(LimitRow, { limit });
    
    expect(screen.getByText('5-Hour Limit')).toBeInTheDocument();
    expect(screen.getByText('75%')).toBeInTheDocument();
  });
});
```

### Cross-Platform Testing Requirements
| Test Type | macOS | Windows | Notes |
|-----------|-------|---------|-------|
| Unit tests | ✅ | ✅ | Must pass on both |
| Frontend tests | ✅ | ✅ | Platform-agnostic |
| Dark/Light mode | ✅ | N/A | macOS only |
| DPI scaling | Retina | 100%, 150%, 200% | Manual verification |
| Installer | DMG mount | MSI install/uninstall | Manual verification |

---

## 6. Git Workflow

### Branch Naming
- `feat/icon-generation` - New features
- `fix/tray-positioning` - Bug fixes
- `refactor/api-client` - Code refactoring
- `docs/readme-update` - Documentation
- `build/macos-dmg` - Build configuration

### Commit Message Format
```
<type>(<scope>): <subject>

<body>

<footer>
```

**Examples**:
```
feat(icon): add cross-platform icon generation module

- macOS: Template PNG for dark/light mode
- Windows: Dynamic ICO with percentage rendered

Closes #12

---

fix(credentials): handle keyring errors gracefully

Previously crashed on missing keychain entry.
Now returns None for missing keys.

---

test(api): add tests for rate limit backoff

Covers exponential backoff: 1s, 2s, 4s, 8s, max 30s
```

### Pre-Commit Checklist
- [ ] All tests pass (`cargo test && npm run test`)
- [ ] Type checking passes (`npm run check`)
- [ ] No console.log statements in production code
- [ ] No hardcoded credentials or API keys
- [ ] Platform-specific code uses `#[cfg]` attributes

---

## 7. Boundaries & Constraints

### ✅ Always Do
- **Run tests before commits**: `cargo test && npm run test`
- **Use platform abstraction**: All platform-specific code in `src-tauri/src/platform/`
- **Secure credentials**: Always use `keyring` crate, never plain text
- **Handle errors gracefully**: Use `Result<T, E>` in Rust, try/catch in TypeScript
- **Follow TDD**: Write tests first, then implementation
- **Update documentation**: Keep README.md and AGENT.md in sync with code

### ⚠️ Ask First
- **Adding new dependencies**: Check bundle size impact
- **Changing API endpoints**: Claude's API is unofficial
- **Modifying build configuration**: May affect both platforms
- **Database schema changes**: N/A (no database in this project)
- **Changing icon formats**: Affects platform-specific behavior

### 🚫 Never Do
- **Never commit secrets**: No session keys, API keys, or credentials
- **Never use `.` in keyring service names**: Causes Windows Credential Manager issues
- **Never skip cross-platform testing**: Test on both macOS and Windows
- **Never use cross-compilation**: Build on native runners only (GitHub Actions matrix)
- **Never hardcode platform assumptions**: Use `#[cfg(target_os = "...")]`
- **Never log session keys**: Even in debug mode
- **Never modify `node_modules/` or `target/`**: Generated directories
- **Never skip error handling**: All API calls must handle failures

---

## 8. Platform-Specific Gotchas

### macOS
- **Ghost menu bar icon (Sonoma #9480)**: Test on macOS 14.4+, may need workaround
- **Template icons**: Use `tray.icon_as_template(true)` for dark/light mode
- **Keychain access**: First run may prompt user for permission
- **Code signing**: Required for distribution (needs Apple Developer account)
- **Notarization**: Required for Gatekeeper (macOS 10.15+)

### Windows
- **DPI scaling issues (#9335)**: Test at 100%, 150%, 200% scaling
- **WebView2 dependency**: Bundle bootstrapper in MSI installer
- **Credential Manager**: Service names with `.` cause issues (use `usage4claude`)
- **System tray icon**: Must be ICO format with percentage rendered
- **MSI installer**: Requires WiX toolset

---

## 9. API Integration

### Claude API Endpoints
```
# Get organization ID
GET https://claude.ai/api/organizations
Headers:
  Cookie: sessionKey=sk-ant-sid...

# Get usage data
GET https://claude.ai/api/organizations/{org_id}/usage
Headers:
  Cookie: sessionKey=sk-ant-sid...

# Get extra usage data
GET https://claude.ai/api/organizations/{org_id}/extra_usage
Headers:
  Cookie: sessionKey=sk-ant-sid...
```

### Rate Limiting
- **Exponential backoff**: 1s, 2s, 4s, 8s, max 30s
- **Smart refresh intervals**:
  - >80% usage: 1 minute
  - 50-80% usage: 5 minutes
  - <50% usage: 10 minutes

### Error Handling
```rust
// ✅ GOOD: Graceful degradation
match api_client.fetch_usage(&org_id).await {
    Ok(usage) => update_ui(usage),
    Err(ApiError::RateLimit) => schedule_retry(),
    Err(ApiError::Unauthorized) => show_reauth_prompt(),
    Err(e) => log_error_and_continue(e),
}

// ❌ BAD: Crash on error
let usage = api_client.fetch_usage(&org_id).await.unwrap();
```

---

## 10. Distribution

### macOS (DMG)
```bash
# Build universal binary (Intel + Apple Silicon)
npm run tauri build -- --target universal-apple-darwin

# Output: src-tauri/target/release/bundle/dmg/Usage4Claude_0.1.0_universal.dmg
```

**Requirements**:
- macOS 13+ (Ventura)
- Code signing certificate (for distribution)
- Notarization (for Gatekeeper)

### Windows (MSI)
```bash
# Build MSI installer
npm run tauri build -- --target x86_64-pc-windows-msvc

# Output: src-tauri/target/release/bundle/msi/Usage4Claude_0.1.0_x64_en-US.msi
```

**Requirements**:
- Windows 10/11
- WiX toolset (installed automatically by Tauri)
- WebView2 (bundled in installer)

---

## 11. Known Issues & Risks

| Issue | Severity | Platform | Mitigation |
|-------|----------|----------|------------|
| Ghost menu bar icon (Sonoma #9480) | Medium | macOS | Test on macOS 14.4+, implement workaround |
| DPI scaling issues (#9335) | Medium | Windows | Test all DPI levels thoroughly |
| Claude API changes | **High** | Both | Implement graceful error state, monitor API |
| WebView2 dependency | Low | Windows | Bundle bootstrapper in installer |
| No cross-compilation | High | Both | Use GitHub Actions matrix builds |

### API Risk Disclaimer
⚠️ **This application uses Claude's unofficial internal API**. This API is not publicly documented and may change at any time without notice. If Anthropic modifies their API, this application may stop working until updated. Use at your own discretion.

---

## 12. Development Workflow

### Starting a New Feature
1. **Read the plan**: Check `.sisyphus/plans/usage4claude-crossplatform.md`
2. **Read accumulated knowledge**: Check `.sisyphus/notepads/*/learnings.md`
3. **Write tests first** (TDD): Create failing tests
4. **Implement feature**: Make tests pass
5. **Refactor**: Clean up while keeping tests green
6. **Manual verification**: Test on both platforms if applicable
7. **Commit**: Follow commit message format

### Debugging
```bash
# Rust: Enable debug logging
RUST_LOG=debug npm run tauri dev

# Frontend: Check browser console
# Open DevTools in Tauri window: Cmd+Option+I (macOS) or F12 (Windows)

# Rust: Run specific test with output
cargo test test_name -- --nocapture --test-threads=1
```

### Common Tasks
```bash
# Add Rust dependency
cd src-tauri && cargo add <crate-name>

# Add npm dependency
npm install <package-name>

# Update Tauri
npm install @tauri-apps/cli@latest @tauri-apps/api@latest

# Clean build artifacts
cargo clean
rm -rf node_modules package-lock.json
npm install
```

---

## 13. Success Criteria

### Definition of Done
- [ ] `cargo build --release` succeeds on macOS AND Windows
- [ ] `npm run build` succeeds for frontend
- [ ] All unit tests pass (`cargo test` and `npm run test`) on both platforms
- [ ] App launches correctly on macOS 13, 14, 15
- [ ] App launches correctly on Windows 10, 11
- [ ] Menu bar icon adapts to dark/light mode (macOS)
- [ ] System tray icon displays percentage clearly at 100%, 150%, 200% DPI (Windows)
- [ ] Credentials stored in Keychain (macOS) / Credential Manager (Windows)
- [ ] DMG installer works on clean macOS system
- [ ] MSI installer works on clean Windows system

### Verification Commands
```bash
# All Rust tests pass
cargo test

# All frontend tests pass
npm run test

# Type checking
npm run check

# Build for current platform
npm run tauri build
```

---

## 14. Resources

### Documentation
- [Tauri v2 Docs](https://v2.tauri.app/)
- [Svelte 5 Docs](https://svelte.dev/docs/svelte/overview)
- [SvelteKit Docs](https://kit.svelte.dev/docs)
- [Vitest Docs](https://vitest.dev/)

### Key Dependencies
- **Rust**: `tauri`, `serde`, `reqwest`, `keyring`, `image`, `chrono`
- **Frontend**: `svelte`, `@sveltejs/kit`, `@tauri-apps/api`, `vitest`

### Original Reference
- [Original macOS app](https://github.com/f-is-h/Usage4Claude)

---

## 15. AI Agent Guidelines

### When Working on This Project

#### Context Management
- **Read first**: Always check `.sisyphus/notepads/*/learnings.md` for accumulated knowledge
- **Append findings**: After completing tasks, append learnings (never overwrite)
- **Reference the plan**: `.sisyphus/plans/usage4claude-crossplatform.md` is the source of truth

#### Task Execution
- **Follow TDD**: Write tests first, then implementation
- **Platform awareness**: Always consider both macOS and Windows
- **Test on both platforms**: Don't assume cross-platform compatibility
- **Verify manually**: Some things can't be unit tested (DPI scaling, dark mode)

#### Code Generation
- **Use platform abstraction**: Put platform-specific code in `src-tauri/src/platform/`
- **Use `#[cfg]` attributes**: For compile-time platform selection
- **Handle errors**: Never use `.unwrap()` in production code
- **Type everything**: Use TypeScript types, Rust types, no `any`

#### Common Pitfalls to Avoid
- ❌ Assuming macOS behavior works on Windows (and vice versa)
- ❌ Hardcoding paths or platform-specific values
- ❌ Skipping tests because "it's simple"
- ❌ Using `.` in keyring service names (Windows issue)
- ❌ Logging sensitive data (session keys)
- ❌ Cross-compilation (use native builds only)

#### When Stuck
1. Check `.sisyphus/notepads/*/issues.md` for known problems
2. Check `.sisyphus/notepads/*/decisions.md` for architectural choices
3. Consult Tauri docs for platform-specific APIs
4. Test on the actual platform (don't assume)

---

**Last Updated**: 2025-01-25  
**Project Version**: 0.1.0  
**Tauri Version**: 2.x  
**Svelte Version**: 5.x
