# Usage4Claude

A cross-platform menu bar application for monitoring your Claude AI usage quotas.

![Usage4Claude Screenshot](docs/screenshot.png)

## Features

- **Real-time Usage Monitoring**: Track your 5-hour and 7-day Claude usage limits
- **Color-coded Indicators**: Green (<70%), Orange (70-90%), Red (>90%)
- **Smart Refresh**: Automatically adjusts refresh rate based on usage level
- **Secure Credential Storage**: Uses system Keychain (macOS) / Credential Manager (Windows)
- **Cross-platform**: Works on macOS 13+ and Windows 10/11
- **Auto-update**: Automatically checks for and installs updates

## Installation

### macOS

1. Download the latest `.dmg` from [Releases](https://github.com/f-is-h/Usage4Claude/releases)
2. Open the DMG and drag Usage4Claude to Applications
3. Launch Usage4Claude from Applications

### Windows

1. Download the latest `.msi` from [Releases](https://github.com/f-is-h/Usage4Claude/releases)
2. Run the installer
3. Launch Usage4Claude from the Start Menu

## Getting Your Session Key

Usage4Claude requires your Claude session key to access your usage data.

1. Open [claude.ai](https://claude.ai) in your browser and sign in
2. Open Developer Tools (F12 or Cmd+Option+I on macOS)
3. Go to **Application** → **Cookies** → **claude.ai**
4. Find the `sessionKey` cookie and copy its value
5. Paste it into the Usage4Claude onboarding wizard

> **Note**: Your session key is stored securely in your system's credential manager and never transmitted anywhere except directly to Claude's API.

## Development

### Prerequisites

- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/)
- [Tauri CLI](https://tauri.app/start/prerequisites/)

### Setup

```bash
# Clone the repository
git clone https://github.com/f-is-h/Usage4Claude.git
cd Usage4Claude

# Install dependencies
npm install

# Run in development mode
npm run tauri dev
```

### Testing

```bash
# Run frontend tests
npm run test

# Run Rust tests
cd src-tauri && cargo test
```

### Building

```bash
# Build for current platform
npm run tauri build
```

## Architecture

- **Frontend**: Svelte 5 with TypeScript
- **Backend**: Rust with Tauri v2
- **Testing**: Vitest (frontend), cargo test (backend)

## API Disclaimer

This application uses Claude's **unofficial internal API** to fetch usage data. This API is not publicly documented and may change at any time without notice. 

If Anthropic modifies their API, this application may stop working until updated. Use at your own discretion.

## License

MIT

## Credits

- Original macOS version: [f-is-h/Usage4Claude](https://github.com/f-is-h/Usage4Claude)
- Built with [Tauri](https://tauri.app/)
