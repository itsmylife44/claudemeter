# Screenshot Guide

The README currently uses SVG placeholder images. To replace them with real screenshots:

## Replacing Placeholders

Replace the `.svg` files with `.png` screenshots, then update the README file extensions.

| Current (SVG) | Replace with (PNG) | Description |
|---------------|-------------------|-------------|
| `screenshot-light.svg` | `screenshot-light.png` | Main app in light mode |
| `screenshot-dark.svg` | `screenshot-dark.png` | Main app in dark mode |
| `popover.svg` | `popover.png` | The usage popover window |
| `settings.svg` | `settings.png` | Settings panel |
| `onboarding.svg` | `onboarding.png` | Setup wizard |
| `menubar.svg` | `menubar.png` | Menu bar with app icon |

## How to Take Screenshots

### macOS
```bash
npm run tauri dev
# Then use Cmd + Shift + 4, then Space to capture window
```

### Windows
```bash
npm run tauri dev
# Then use Win + Shift + S for Snipping Tool
```

### Linux
```bash
npm run tauri dev
# Use gnome-screenshot, flameshot, or similar
```

## Tips

- Capture in both light and dark mode
- Crop tightly around the window
- Use PNG format for best quality
- Recommended sizes: 400-800px width
