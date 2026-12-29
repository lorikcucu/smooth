#!/bin/sh
# Makes the pictures of the readme from nothing. Run it in the root of the repository, in Git Bash: film/pictures.sh [smooth.exe]
# It needs Python with numpy, scipy, pillow and moderngl, and a graphics card. No music and no ffmpeg.
set -e
smooth=${1:-./target/release/smooth.exe}
mkdir -p film/art film/layers
python film/src/art.py
python film/src/walls.py

root="$(pwd -W)/film"
layers() {
    name=$1
    shift
    "$smooth" --render layers "$root/layers/$name" "cover=$root/art/cover.png" "face=$root/art/face.png" "icon=$root/art/notes.png" "$@"
}
layers dark accent=#8b7bff scale=2 bar start home quick
layers light light accent=#d9486f scale=2 bar settings-launcher sound
layers clips accent=#8b7bff scale=2 clips shot pill-shot
layers banner-violet accent=#8b7bff scale=6 bar bar-switched pill-music pill-toast
layers banner-coral accent=#ff7d5c scale=6 bar bar-switched pill-music pill-toast
layers banner-mint accent=#2fd0b0 scale=6 bar bar-switched pill-music pill-toast

python film/src/readme.py
python film/src/banner.py docs/images/banner.webp
