# FastFile

A fast, minimalist file manager built with **Rust** and **egui**.

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)

## Features

- **Lightning Fast**: Built with Rust and virtual scrolling for handling 100k+ files
- **Auto Preview**: Instant preview of text, code, images, and binary files
- **Dark Theme**: Beautiful dark interface by default
- **Keyboard Navigation**: Navigate efficiently without touching the mouse
- **Minimalist Design**: Clean, distraction-free interface
- **Resizable Preview**: Adjustable preview pane width
- **File Icons**: Colorful emoji icons for different file types
- **Hidden Files**: Shows hidden files by default
- **Auto-refresh**: Watches file system changes automatically

## Screenshots

*Screenshots coming soon*

## Installation

### Prerequisites

- Rust 1.70 or higher
- (For Windows builds on Linux) mingw-w64

### Build from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/fastfile.git
cd fastfile

# Build for current platform
cargo build --release

# Run
./target/release/fastfile
```

### Build for Windows (from Linux)

**On Fedora:**
```bash
sudo dnf install mingw64-gcc mingw64-gcc-c++ mingw64-binutils
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

**On Ubuntu/Debian:**
```bash
sudo apt-get install mingw-w64
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The Windows executable will be at:
`target/x86_64-pc-windows-gnu/release/fastfile.exe`

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `↑` / `↓` | Navigate files |
| `Enter` | Open file / Enter directory |
| `Backspace` | Go to parent directory |
| `Space` | Toggle full preview |
| `F5` | Refresh directory |
| `Ctrl+F` | Search files (coming soon) |
| `Delete` | Move to trash (coming soon) |

## Configuration

Configuration is stored at:
- **Linux**: `~/.config/fastfile/config.toml`
- **Windows**: `%APPDATA%\fastfile\config.toml`
- **macOS**: `~/Library/Application Support/fastfile/config.toml`

### Example Config

```toml
show_hidden_files = true
preview_pane_width = 350.0
preview_debounce_ms = 150
```

## Supported File Types

### Preview Support
- **Text/Code**: `.txt`, `.md`, `.rs`, `.py`, `.js`, `.html`, `.css`, `.json`, `.toml`, `.yaml`, and more
- **Images**: `.png`, `.jpg`, `.jpeg`, `.gif`, `.bmp`, `.webp`
- **Binary**: Hex dump view with ASCII representation

### Icons by File Type
- 📁 Folders
- 📄 Text files
- 🦀 Rust files
- 🐍 Python files
- 📜 JavaScript/TypeScript
- 🖼️ Images
- 🎵 Audio
- 🎬 Video
- 📦 Archives
- ⚙️ Executables

## Architecture

```
fastfile/
├── src/
│   ├── main.rs          # Application entry point
│   ├── app.rs           # Main application state
│   ├── config.rs        # Configuration management
│   ├── fs/              # File system operations
│   │   ├── scanner.rs   # Async directory scanning
│   │   ├── watcher.rs   # File system events
│   │   └── operations.rs # File operations
│   ├── ui/              # User interface
│   │   ├── file_list.rs # Virtual file list
│   │   ├── preview.rs   # Preview pane
│   │   ├── toolbar.rs   # Navigation bar
│   │   └── theme.rs     # Dark theme
│   └── preview/         # Preview handlers
       └── mod.rs
```

## Performance

- **Startup**: ~100ms
- **Memory**: ~30MB baseline
- **Large Directories**: Handles 100,000+ files smoothly with virtual scrolling
- **Binary Size**: ~10MB (release build)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Built with [egui](https://github.com/emilk/egui) - Immediate mode GUI in Rust
- File watching powered by [notify](https://github.com/notify-rs/notify)
- Syntax highlighting with [syntect](https://github.com/trishume/syntect)