# VietKey AI

Lightweight Vietnamese input-method foundation for Windows, written in Rust 2021.

## Architecture

```text
src/
├── main.rs                 # Process entry point
├── lib.rs                  # Public module boundaries
├── hooks/                  # Windows hooks and global-hotkey registration
│   └── mod.rs
├── ime/
│   ├── mod.rs
│   ├── engine.rs           # Portable input/mode state and replacement edits
│   ├── transliteration.rs  # Telex/VNI syllable transformation
│   └── encoding.rs         # Unicode normalization and accent removal
└── system/
    ├── mod.rs
    ├── config.rs           # Versioned JSON configuration
    ├── memory.rs           # Process working-set measurement
    └── startup.rs          # Per-user Windows Run registry entry
```

Planned feature modules:

```text
src/
├── gui/                    # Five-tab UI, tray, overlay, translation tooltip
├── text_tools/             # Local text transformations and clipboard
└── ai_voice/               # Audio capture, speech recognition, AI failover
```

The default build includes the portable core and Windows system integration;
`gui`, `voice`, and `ai` are opt-in Cargo features so unused UI, audio, and
network dependencies are not linked into the base executable. Windows hooks,
registry access, and process-memory measurement are isolated behind
`cfg(target_os = "windows")`.

The portable IME engine produces text edits for a host to apply; the Windows
keyboard hook is not yet connected to it and currently passes events through.
The opt-in mouse hook supports click-to-type and never persists or logs typed
text. API credentials should be stored in Windows Credential Manager rather
than plaintext in `config.json` when the AI module is implemented.

## Build

```sh
cargo build --release
```

Build and run the Windows application on Windows. The portable core can also be
checked on other platforms; Windows system operations return an explicit
unsupported-platform error there.
