#!/bin/bash
set -e
cd "$(dirname "$0")/.."
work=target/art
mkdir -p $work
cargo run -q --example logo 12 > $work/ghost.pam
convert $work/ghost.pam $work/ghost.png
convert $work/ghost.png -trim +repage -resize x440 -strip assets/readme/logo.png
python3 art/icon.py $work/ghost.png assets/icon.ico
node art/shot.js banner.html 1600 520 assets/readme/banner.png
node art/shot.js desk.html 1280 720 $work/desk.png
