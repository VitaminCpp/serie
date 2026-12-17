# Compatibility

## Supported terminal emulators

These image protocols are supported:

- Sixel (Windows Terminal 1.22 or later)
- [Inline Images Protocol (iTerm2)](https://iterm2.com/documentation-images.html)
- [Terminal graphics protocol (kitty)](https://sw.kovidgoyal.net/kitty/graphics-protocol/)
  - Supports both the existing graphics protocol mode and [the Unicode placeholder](https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders) mode.

### Sixel

This fork selects Sixel automatically when `WT_SESSION` is nonempty outside tmux.
Recognized Kitty-compatible terminals, VS Code, WezTerm, iTerm2 and Rio retain their own protocols even if they inherit `WT_SESSION`.
To force it, run `serie --protocol sixel` in a Git repository or add this to your configuration file:

```toml
[core.option]
protocol = "sixel"
```

With a nonempty `WT_SESSION`, Sixel always uses Windows Terminal's fixed 10 × 20 pixel grid per cell, including under WSL and at different zoom levels.
Without `WT_SESSION`, Serie uses the pixel dimensions reported by the operating system at startup, falling back to 10 × 20 when unavailable.
If a graph row is too wide after resizing, Serie hides that row's image until it fits again to keep adjacent text visible.
If the cell size changes, restart Serie. Sixel supports up to 256 colors per row and binary transparency.
Pixels with less than 50% opacity are transparent.

### Inline Images Protocol

| Terminal emulator                                                                   | Note                                                                                                                                         |
| ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| [iTerm2](https://iterm2.com)                                                        | But slower than other terminals                                                                                                              |
| [WezTerm](https://wezfurlong.org/wezterm/)                                          |                                                                                                                                              |
| [Rio](https://rioterm.com)                                                          |                                                                                                                                              |
| [VSCode integrated terminal](https://code.visualstudio.com/docs/terminal/basics) \* | Requires the [`terminal.integrated.enableImages` setting](https://code.visualstudio.com/docs/terminal/advanced#_image-support) to be enabled |

\*Not only the VSCode integrated terminal, but any terminal emulator using [xterm.js](https://xtermjs.org) may basically work in the same way as long as [image display feature is enabled](https://github.com/xtermjs/xterm.js/tree/master/addons/addon-image).

### Terminal graphics protocol

| Terminal emulator                         | Unicode placeholder | Note |
| ----------------------------------------- | ------------------- | ---- |
| [kitty](https://sw.kovidgoyal.net/kitty/) | ○                  |      |
| [Ghostty](https://ghostty.org)            | ○                  |      |
| [Rex](https://www.superlogical.com/rex)   | ○                  |      |

Rendering using Unicode Placeholder is available by explicitly specifying `kitty-unicode` as `protocol` option or config.

### Partially supported environments

- tmux is supported only when using the kitty Unicode placeholder protocol.
  - Requires `set -g allow-passthrough on` in tmux.conf (version 3.2+).

### Unsupported environments

- Other terminal multiplexers (screen, Zellij, etc.) other than those listed in [Partially supported environments](#partially-supported-environments) are not supported.
- Upstream Serie does not officially support Windows. Please refer to [the related issue](https://github.com/lusingander/serie/issues/147#issuecomment-4192875627).
