#!/usr/bin/env bash
# Runs the phone test on the connected phone. Results go to runs/phone-test/.
#
#   ./phone-test.sh install            build the app and put it on the phone
#   ./phone-test.sh start [options]    start it, e.g. --es mode empty --ef fps 120
#   ./phone-test.sh long [options]     run for 9 minutes and save the results
#   ./phone-test.sh launches           start it 10 times, with a picture of each
#   ./phone-test.sh returns            leave and return 10 times, with a picture of each
#
# Options: --es mode empty|load|scene, --ef fps 60|120, --es threads one, --es graphics simple
set -euo pipefail
cd "$(dirname "$0")"
source ../../env.sh

app=com.argvader.mutantfishtank
results=../../runs/phone-test
mkdir -p "$results"

start() { adb shell am start -W -n "$app/.MainActivity" "$@" > /dev/null; }
picture() { adb exec-out screencap -p > "$results/$1.png"; }
process() { adb shell pidof "$app" || true; }

command="${1:-}"
[ $# -eq 0 ] || shift
case "$command" in
  install)
    apk="$(./build-phone.sh | tail -1)"
    adb install -r "$apk"
    ;;
  start)
    adb shell am force-stop "$app"
    start "$@"
    ;;
  long)
    name="long-$(date +%Y%m%d-%H%M%S)"
    adb shell am force-stop "$app"
    adb logcat -c
    adb shell dumpsys battery | grep -E 'powered|level|temperature' > "$results/$name.txt"
    echo "options: $*" >> "$results/$name.txt"
    start "$@"
    sleep 550
    picture "$name"
    adb logcat -d | grep -E 'phone test|panicked|AdapterInfo' >> "$results/$name.txt" || true
    adb shell dumpsys battery | grep -E 'level|temperature' >> "$results/$name.txt"
    tail -5 "$results/$name.txt"
    ;;
  launches)
    for try in $(seq 1 10); do
      adb shell am force-stop "$app"
      start "$@"
      sleep 6
      picture "launch-$try"
      [ -n "$(process)" ] && echo "launch $try: running" || echo "launch $try: STOPPED"
    done
    echo "Now look at $results/launch-*.png"
    ;;
  returns)
    adb shell am force-stop "$app"
    start "$@"
    sleep 6
    first="$(process)"
    for try in $(seq 1 10); do
      adb shell input keyevent KEYCODE_HOME
      sleep 3
      start
      sleep 5
      picture "return-$try"
      [ -n "$first" ] && [ "$(process)" = "$first" ] && echo "return $try: same run" || echo "return $try: RESTARTED"
    done
    echo "Now look at $results/return-*.png"
    ;;
  *)
    sed -n '2,10p' "$0"
    exit 1
    ;;
esac
