<div align="center">

<img src="assets/autotyper.png" width="96" alt="">

# Auto Typer

**Types text for you where paste is blocked.**
Remote Desktop lock screens, CyberArk PSM sessions, VM consoles, locked-down servers.

[![CI](https://github.com/viru185/AutoTyper/actions/workflows/ci.yml/badge.svg)](https://github.com/viru185/AutoTyper/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/viru185/AutoTyper)](https://github.com/viru185/AutoTyper/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<img src="docs/screenshot.png" width="480" alt="The Auto Typer window">

</div>

---

Copy-paste often does not work exactly where you need it: the Windows sign-in screen of a
Remote Desktop session, a hypervisor console, a jump server with clipboard redirection turned off.
Auto Typer takes your text (usually a long generated password) and types it into the focused
window, one keystroke at a time, as if you typed it yourself.

- **Single small executable**: about 4.5 MB on Windows (4 MB macOS, 8 MB Linux), no installer,
  no runtime, starts instantly.
- **Types like a real keyboard**: key presses (scan codes with Shift/AltGr) by default, which
  get through RDP hops, jump servers, VM consoles and web gateways. Unicode input is available too.
- **Server keyboard layout**: pick the layout of the machine you type into (US / India, UK), so
  `@ " # \ ~` come out right even when your PC uses a different layout.
- **Safe by design**: stops on <kbd>Esc</kbd>, when the mouse moves or when another window takes
  the focus. Refuses to type into its own window. Never saves the text.
- **Small, always-on-top window**: just the text and a Start button; settings stay out of sight
  until you open them.
- **Multi-line text** with masking, character/line counts, adjustable speed and countdown.
- **Type the clipboard** without opening a window: from the Start menu, PowerToys Command Palette,
  the tray icon or a global hotkey.
- **Cross-platform**: Windows (primary), Linux (X11) and macOS.

## Install

### Windows

1. Download `autotyper-windows-x86_64.exe` (or `-aarch64`) from the
   [latest release](https://github.com/viru185/AutoTyper/releases/latest).
2. Run it, open the settings (gear icon) and click **Install**. Or, from a terminal:

   ```powershell
   .\autotyper-windows-x86_64.exe --install
   ```

This copies Auto Typer to `%LOCALAPPDATA%\Programs\AutoTyper` (no admin rights needed) and adds
two Start menu entries, so you can launch it from the Start menu, Windows Search,
**PowerToys Command Palette** (<kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>) or PowerToys Run:

| Entry | What it does |
|---|---|
| **Auto Typer** | Opens the window. |
| **Auto Typer - Type clipboard** | Types the clipboard into the window you were using, after 2 seconds. No window. |

It also appears in *Settings → Apps → Installed apps*, where you can uninstall it
(or run `autotyper --uninstall`).

> Windows SmartScreen may warn about an unsigned download. Click *More info → Run anyway*,
> or build it yourself (see below).

### Linux

```sh
tar -xzf autotyper-linux-x86_64.tar.gz
./autotyper/autotyper --install    # ~/.local/bin + application launcher entries
```

Needs an X11 session (Wayland compositors block synthetic keyboard input) and `libxkbcommon`.

### macOS

```sh
tar -xzf autotyper-macos-universal.tar.gz
xattr -d com.apple.quarantine autotyper/autotyper   # the binary is not notarized
./autotyper/autotyper
```

On first use, allow it in *System Settings → Privacy & Security → Accessibility*.

## Usage

### The window

1. Paste the text (clipboard icon, double-click the text box, or <kbd>Ctrl</kbd>+<kbd>V</kbd>).
2. Press **Start** (<kbd>Ctrl</kbd>+<kbd>Enter</kbd>). Or press **Paste & start**
   (<kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>V</kbd>) to do both at once.
3. Auto Typer hands the keyboard focus back to the window you used before (for example the
   Remote Desktop session) and stays on top, showing the countdown and then the progress.
   If needed, click into the target field during the countdown.
4. It types the text. Close or minimize the window when you no longer need it.

Press <kbd>Esc</kbd> or move the mouse to stop. After a successful run the text is cleared;
after a cancelled or failed run it stays, so you can try again.

| Icon | |
|---|---|
| eye | show / hide the text |
| clipboard | paste from the clipboard |
| × | clear the text |
| pin | keep the window on top (on by default) |
| gear | settings: countdown, speed, input method, server keyboard, Enter after the text, tray icon, install |

### Type the clipboard from anywhere

Copy the password, press <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd>, type
`type clip`, press <kbd>Enter</kbd>: Command Palette closes, the focus returns to your previous
window and Auto Typer types the clipboard into it two seconds later.

### Tray icon and hotkey (optional)

In the settings (gear icon), turn on **Tray icon**. Then:

- <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>V</kbd> (configurable) types the clipboard
  into the focused window;
- the tray menu has *Type clipboard* and *Open Auto Typer*;
- **Start the tray icon when I sign in** starts it with Windows / your desktop session.

The tray process has no window and uses about 2 MB of private memory.

> A full-screen Remote Desktop window may capture global hotkeys. Use the windowed mode, or the
> Start menu / Command Palette entry instead.

### Command line

```text
autotyper                      open the window
autotyper --clipboard          type the clipboard into the focused window, then exit
          -d, --delay <s>      wait first (default 2)
          -m, --mode <mode>    scancode (key presses, default) or unicode
          -l, --layout <name>  server keyboard: local (default), us (also India) or uk
          -s, --speed <ms>     pause between keystrokes (default 20)
              --enter          press Enter after the text
autotyper --background         tray icon + global hotkey
autotyper --install            install for this user, add Start menu entries
autotyper --uninstall [--purge] [--quiet]
autotyper --help | --version
```

## Which input method?

| | Key presses (default) | Unicode |
|---|---|---|
| Remote Desktop, including the lock screen | ✅ | ✅ |
| Server to server (RDP inside RDP, jump hosts), VM consoles, KVM switches, browser gateways | ✅ | ❌ often ignored |
| Characters not on the keyboard layout (emoji, rare symbols) | sent as Unicode | ✅ |
| Caps Lock on | ✅ (temporarily switched off) | ✅ |

### Server keyboard layout

A key press only says *which key* was pressed; the machine that receives it decides which
character that key means. If your PC and the server use different layouts, some characters
come out swapped. For example, a UK laptop typing into a server with the Indian (or US) layout
turns `@` into `"`, `"` into `@`, `#` into `\` and so on.

Set **Server keyboard** in the settings (gear icon) to the server's layout:

| Server keyboard | Use for |
|---|---|
| Same as this PC | servers with the same layout as your PC (default) |
| US / India | US English and English (India) servers (same keys) |
| UK | United Kingdom servers |

The built-in layouts are checked against the Windows layout files in the tests.

If a target misses or garbles characters, slow down (**Safe** = 60 ms per key), check the
server keyboard, or switch the input method.

## Troubleshooting

- **"The focused window runs as administrator"**: Windows does not let normal apps type into
  elevated windows. Run Auto Typer as administrator for those.
- **Nothing is typed into the Remote Desktop sign-in screen**: click into the password field
  during the countdown; some sessions need a click to wake up first.
- **Wrong characters** (`@` and `"` swapped, `#` typed as `\`, ...): the server's keyboard
  layout differs from yours. Set **Server keyboard** to the server's layout.
- **Typing stops on its own**: it stops when the mouse moves or another window takes the focus.
  Both can be turned off in the settings (gear icon).

## Privacy

- The text is kept in memory only while needed, cleared after a successful run, and wiped from
  memory when the app exits. It is never written to disk, logged or sent anywhere.
- Settings (countdown, speed, ...) are stored in `%APPDATA%\AutoTyper\settings.toml`,
  `~/.config/autotyper/settings.toml` or `~/Library/Application Support/AutoTyper/settings.toml`.
- Auto Typer makes no network connections.

## Build from source

Requirements: [Rust](https://rustup.rs) (stable). On Windows, the
[Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the
*Desktop development with C++* workload. On Linux, `libxkbcommon-dev`.

```sh
git clone https://github.com/viru185/AutoTyper
cd AutoTyper
cargo build --release        # target/release/autotyper(.exe)
cargo test
```

`cargo build --release --no-default-features` builds without the tray/hotkey support.

### Project layout

```text
src/
  main.rs            entry point: hands the arguments to lib.rs
  lib.rs             command dispatch
  cli.rs             argument parsing and --help
  app.rs             the window (egui)
  agent.rs           tray icon + global hotkey (--background)
  typing/            the typing engine
    mod.rs           countdown, keystroke loop, abort checks
    plan.rs          key press vs Unicode, per character (pure, unit tested)
    windows.rs       Windows backend (SendInput)
    enigo_backend.rs macOS / Linux backend
  clipboard.rs       type-the-clipboard
  install/           per-user install, Start menu / launcher entries
  autostart.rs       start with Windows / at login
  instance.rs        single instance + messages between instances
  settings.rs        settings file
  text.rs            text → keystrokes
build.rs             embeds the icon, version info and Windows manifest
```

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE)
