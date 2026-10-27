# File Slinging Slasher - Setup Guide

This document provides a step-by-step guide to setting up the `file-slinging-slasher` project on a new device. 

## Prerequisites

Ensure the following dependencies are installed on your new device before proceeding:

1. **Rust & Cargo**: Required to build the project.
   - Install via rustup: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
2. **GTK4 Development Libraries**: Required by the `gtk4` Rust crate.
   - Ubuntu/Debian/Zorin OS: `sudo apt update && sudo apt install libgtk-4-dev build-essential`
   - Fedora: `sudo dnf install gtk4-devel gcc`
   - Arch Linux: `sudo pacman -S gtk4 base-devel`
3. **FFmpeg**: Required at runtime for video trimming.
   - Ubuntu/Debian/Zorin OS: `sudo apt install ffmpeg`
   - Fedora: `sudo dnf install ffmpeg`
   - Arch Linux: `sudo pacman -S ffmpeg`

## 1. Environment Configuration

1. Copy the example environment file:
   ```bash
   cp .env.example .env
   ```
2. (Optional) Adjust variables in `.env` if you need to configure custom logging levels (`RUST_LOG`).

## 2. Development Setup

To build and run the project locally for development:

1. Open a terminal in the project root.
2. Build the project:
   ```bash
   cargo build
   ```
3. Run the application:
   ```bash
   cargo run
   ```

## 3. Production Build & Installation

To build a release version and install it globally along with the desktop launcher:

1. Make sure the install script is executable:
   ```bash
   chmod +x install.sh
   ```
2. Run the install script (this will ask for `sudo` password to copy files to `/usr/local/bin` and `/usr/share/`):
   ```bash
   ./install.sh
   ```
3. Once installed, you can launch "File Slinging Slasher" directly from your application menu.

## 4. Testing & Validation

Currently, the project relies on manual testing. 
To verify that everything is working:
- Run `cargo check` to ensure the codebase compiles without errors.
- Launch the application and perform a test trim on a sample video to ensure FFmpeg is correctly invoked.
