#!/usr/bin/env python3
"""Sums up what sample-phone.sh recorded, as work per frame at 60 frames per second.

"At full speed" is how long the same work would take if the chip were not slowed down to save power.
"""
import sys
from collections import defaultdict

FRAMES_PER_SECOND = 60
MOST_WORK_MS = 8
GPU_FULL_MHZ = 1200
# The S25 has six cores in the first group and two faster ones in the second.
CPU_FULL_KHZ = (3_532_800, 4_473_600)
FIRST_FAST_CORE = 6

times, gpu, cpu_speed, threads = [], [], (1, 1), {}
cpu, cpu_full = defaultdict(float), defaultdict(float)
for line in open(sys.argv[1]):
    kind, _, rest = line.strip().partition(" ")
    if kind == "T":
        times.append(float(rest.split()[0]))
    elif kind == "G":
        busy, total, mhz, temperature = map(int, rest.split())
        if total:
            gpu.append((busy / total, mhz, temperature))
    elif kind == "C":
        cpu_speed = tuple(map(int, rest.split()))
    elif kind == "S":
        thread, _, name_and_rest = rest.partition(" (")
        name, _, fields = name_and_rest.rpartition(") ")
        fields = fields.split()
        used, core = int(fields[11]) + int(fields[12]), int(fields[36])
        group = int(core >= FIRST_FAST_CORE)
        spent = (used - threads.get(thread, used)) * 10.0
        threads[thread] = used
        cpu[name, thread] += spent
        cpu_full[name, thread] += spent * cpu_speed[group] / CPU_FULL_KHZ[group]

frames = (times[-1] - times[0]) * FRAMES_PER_SECOND
frame_ms = 1000 / FRAMES_PER_SECOND
mean = lambda values: sum(values) / len(values)
busiest = max(cpu, key=cpu.get)
gpu_full = mean([b * m / GPU_FULL_MHZ for b, m, _ in gpu]) * frame_ms
all_threads_full = sum(cpu_full.values()) / frames
print(f"{times[-1] - times[0]:.0f} seconds")
print(f"GPU: {mean([b for b, _, _ in gpu]) * frame_ms:.1f} ms as measured, "
      f"{gpu_full:.1f} ms at full speed, "
      f"average {mean([m for _, m, _ in gpu]):.0f} MHz, "
      f"{gpu[0][2] / 1000:.0f} to {gpu[-1][2] / 1000:.0f} C")
print(f"CPU, all threads: {sum(cpu.values()) / frames:.1f} ms as measured, "
      f"{all_threads_full:.1f} ms at full speed")
print(f"CPU, busiest thread ({busiest[0]}): {cpu[busiest] / frames:.1f} ms as measured, "
      f"{cpu_full[busiest] / frames:.1f} ms at full speed")
passes = max(gpu_full, all_threads_full) <= MOST_WORK_MS
print(f"Limit of {MOST_WORK_MS} ms at full speed: {'PASS' if passes else 'FAIL'}")
