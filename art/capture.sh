#!/bin/bash
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
scene=$1
export DISPLAY=:${2:-61} WINEPREFIX=${WINEPREFIX:-$HOME/.wine} WINEDEBUG=-all TZ=UTC LANG=C XCURSOR_THEME=Adwaita XCURSOR_SIZE=32
work=$root/target/art
out=$work/$scene
win=$root/target/x86_64-pc-windows-gnu/release
tools=$root/target/debug/examples
media=$root/assets/readme
rm -rf "$out"
mkdir -p "$out/data"
export GHOST_DIR="Z:$(echo "$out/data" | tr / '\\')"

Xvfb $DISPLAY -screen 0 1280x720x24 +extension Composite >/dev/null 2>&1 &
screen=$!
sleep 1
xcompmgr >/dev/null 2>&1 &
composer=$!
sleep .5
feh --borderless --geometry 1280x720+0+0 "$work/desk.png" >/dev/null 2>&1 &
wall=$!
sleep .7
python3 "$root/art/cursor.py" &
cursor=$!
sleep .3
trap 'wineserver -k || true; kill $cursor $wall $composer $screen 2>/dev/null || true' EXIT

drive() { wine "$win/examples/drive.exe" "$@"; }
shot() { import -window root "$out/$1.png"; }
app() { wine "$win/yesterdays-ghost.exe" >"$out/log" 2>&1 & sleep 6; }
fakes() {
    local now=$(($(date +%s) % 86400 * 1000 - ${offset:-8000}))
    for ago in "$@"; do "$tools/fake" "$out/data" "$(date -d "-$ago day" +%F)" $now 9 1280 720; done
}
hide_tray() {
    for window in $(xdotool search --onlyvisible --name '.*' 2>/dev/null); do
        eval "$(xdotool getwindowgeometry --shell $window)"
        if [ $HEIGHT -lt 40 ] && [ $WIDTH -gt 100 ] && [ $WIDTH -lt 400 ] && [ $X -lt 5 ]; then
            xdotool windowmove $window -900 -900
        fi
    done
}
record() {
    ffmpeg -loglevel error -y -f x11grab -draw_mouse 1 -framerate 25 -video_size 1280x720 -i $DISPLAY -t "$1" -c:v libx264 -preset ultrafast -crf 10 "$out/clip.mp4"
}
gif() {
    ffmpeg -loglevel error -y -i "$out/clip.mp4" -vf "fps=14,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=160:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" "$out/raw.gif"
    gifsicle -O3 --lossy=30 "$out/raw.gif" -o "$media/$scene.gif"
}

case $scene in
haunt)
    offset=73000 fakes 1
    printf 'recording=on\nghost=on\nsize=large\n' >"$out/data/settings.txt"
    app
    hide_tray
    sleep 5
    drive "glide 800 480 50"
    (
        sleep .5
        drive "glide 240 264 700" click "wait 500" "glide 264 298 300" "wait 400" "glide 656 376 700" "wait 300" "glide 832 512 600" click "wait 300" "glide 1008 240 700"
    ) &
    record 10
    gif
    ;;
race)
    fakes 1
    printf "recording=on\nghost=on\n" >"$out/data/settings.txt"
    mapfile -t rings < <("$tools/course" "$out/data")
    app
    hide_tray
    drive "glide 1200 656 50" "keys 17 18 71"
    steps=()
    for ring in "${rings[@]:1}"; do steps+=("glide $ring 300"); done
    (
        sleep .5
        drive "glide ${rings[0]} 500" "wait 3300" "${steps[@]}"
    ) &
    record 11
    gif
    ;;
week)
    fakes 1 2 3 4
    printf 'recording=on\nhaunted-by=week\nsize=large\n' >"$out/data/settings.txt"
    app
    sleep 6
    hide_tray
    sleep 1
    for i in 1 2 3 4 5 6 7 8; do
        shot week$i
        sleep .7
    done
    drive "glide 880 304 100" menu
    drive "keys 40" "keys 40" "keys 40" "keys 40" "keys 40" "keys 39" "wait 300"
    shot menu
    drive "keys 37" "keys 40" "keys 39" "keys 40" "keys 13" "wait 3000"
    convert "$out/week5.png" -strip "$media/week.png"
    convert "$out"/data/Mouse\ trail\ *.png -resize 1200x -strip "$media/trail.png"
    ;;
esac
