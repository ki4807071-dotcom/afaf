# VietKey AI

Lightweight Vietnamese input-method foundation for Windows, written in Rust 2021.

## Architecture

```text
src/
├── main.rs                 # Process entry point
├── lib.rs                  # Public module boundaries
├── hooks/                  # Windows hooks and global-hotkey registration
│   └── mod.rs
├── gui.rs                  # Native five-tab egui control window
├── ime/
│   ├── mod.rs
│   ├── engine.rs           # Portable input/mode state and replacement edits
│   ├── transliteration.rs  # Telex/VNI syllable transformation
│   └── encoding.rs         # Unicode normalization and accent removal
├── system/
│   ├── mod.rs
│   ├── config.rs           # Versioned JSON configuration
│   ├── memory.rs           # Process working-set measurement
│   └── startup.rs          # Per-user Windows Run registry entry
└── ai_voice/               # Planned audio capture and AI integration
```

The default build opens the native egui control window. `voice`, `ai`, and
`tray` remain opt-in Cargo features so unused audio, network, and tray
dependencies are not linked into the executable. Windows hooks, registry
access, and process-memory measurement are isolated behind
`cfg(target_os = "windows")`.

The GUI has five navigation tabs and persists its basic configuration. Some
controls are informational placeholders: global hotkeys and keyboard-hook
integration, smart app switching, tray behavior, voice, and AI are not yet
connected. The portable IME engine is tested separately. API credentials
should be stored in Windows Credential Manager rather than plaintext in
`config.json` when the AI module is implemented.

## Build

```sh
cargo build --release
```

For a Windows x64 executable:

```sh
cargo build --release --target x86_64-pc-windows-gnu
```

The checked-in GUI executable is `dist/vietkey-ai.exe`. Run it on Windows; the
portable core can also be built on other platforms, where Windows system
operations return an explicit unsupported-platform error.
