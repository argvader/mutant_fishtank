#!/usr/bin/env bash
# Records once a second how busy the phone's chips are and how fast they run, until the app stops
# or the given number of seconds has passed. Bevy's own GPU times are wrong on the Adreno 830.
set -euo pipefail
app=com.argvader.mutantfishtank
adb shell "p=\$(pidof $app); n=0; while [ \$n -lt $1 ] && [ -d /proc/\$p ]; do
  echo \"T \$(cat /proc/uptime)\"
  echo \"G \$(cat /sys/class/kgsl/kgsl-3d0/gpubusy) \$(cat /sys/class/kgsl/kgsl-3d0/clock_mhz) \$(cat /sys/class/kgsl/kgsl-3d0/temp)\"
  echo \"C \$(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_cur_freq) \$(cat /sys/devices/system/cpu/cpufreq/policy6/scaling_cur_freq)\"
  cat /proc/\$p/task/*/stat 2>/dev/null | sed 's/^/S /'
  n=\$((n+1)); sleep 1; done"
