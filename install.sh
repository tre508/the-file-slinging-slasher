#!/bin/bash
set -e

echo "Building File Slinging Slasher (Release)..."
rustup run stable cargo build --release

echo "Installing binary..."
sudo cp target/release/file-slinging-slasher /usr/local/bin/file-slinging-slasher

echo "Installing desktop launcher..."
sudo cp file-slinging-slasher.desktop /usr/share/applications/

echo "Installing icon..."
sudo mkdir -p /usr/share/icons/hicolor/scalable/apps/
sudo cp icon.svg /usr/share/icons/hicolor/scalable/apps/file-slinging-slasher.svg

echo "Installation complete!"
echo "You can now launch 'File Slinging Slasher' from your application menu."
