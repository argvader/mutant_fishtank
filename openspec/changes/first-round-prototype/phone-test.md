# Phone test

First run: 28 December 2026, before the client was built.

- **Phone:** Samsung Galaxy S25 (SM-S931U), Android 17, Adreno 830, on battery, not charging
- **App:** release build, Bevy 0.20.1, one thread, indirect drawing off, anti-aliasing off, audio left out
- **Scene:** six moving creatures under the real rules and bots, the wreck, 4 rocks, 6 plants, one light with shadows, see-through bubbles and both thumb controls

No patched copy of Bevy or its libraries was used.

**Decision:** continue with Bevy. The owner changed the CPU and GPU limits to count work at full speed, for the reason below. The results met every other limit.

## Results

| Check | Limit | At 60 | At 120 (for information) |
|---|---|---|---|
| Length | 9 minutes | 9 minutes | 9 minutes |
| Average frame rate | 60 | 60.0 | 120.0 |
| Frames under 20 ms | 99% | 99.93% | 100% |
| Frames Android dropped | none set | 0 of 36,134 | 0 of 70,311 |
| CPU work per frame, as measured | 8 ms (old) | **9.8 ms** | 5.4 ms |
| CPU work per frame, at full speed | 8 ms (new) | 6.0 ms | 4.1 ms |
| GPU work per frame, as measured | 8 ms (old) | **11.9 ms** | 6.8 ms |
| GPU work per frame, at full speed | 8 ms (new) | 2.0 ms | 2.0 ms |
| Launches drawn correctly | 10 of 10 | 10 of 10 | |
| Returns that kept working | 10 of 10 | 10 of 10 | |
| Battery temperature | none set | 30.9 to 28.8 C | 30.2 to 31.7 C |

20 more launches also kept running.

## Why "as measured" misleads

To save power, the phone slows its chips until they look busy. At 60 frames per second the GPU ran at about 204 of 1,200 MHz. The same scene took *less* measured time per frame at 120 frames per second, only because the chips ran faster. "At full speed" removes that effect: it is how long the work would take with the chip at its top speed. For the CPU it is an estimate, from the speed and core each thread was on once a second.

## Where the CPU work goes

| App | CPU work per frame, at full speed |
|---|---|
| Empty Bevy app, one thread | 3.6 ms |
| Test scene, one thread | 6.0 ms |
| Test scene, several threads | 14.2 ms |

## Problems found

- **See-through objects were missing with Bevy's default settings.** Known for this chip: https://github.com/bevyengine/bevy/pull/26405. Turning off indirect drawing fixed it.
- **One crash with Bevy's default settings,** 5 seconds after starting, with its thread pools limited to one thread. It said "Trying to destroy a SwapchainAcquireSemaphore that is still in use by a SurfaceTexture". The cause is unproven. It did not happen in 10 launches with the default settings and threads, or in any launch with the settings used here. Others report GPU hangs on this chip: https://github.com/bevyengine/bevy/issues/26691.
- **Bevy's own GPU times are wrong on this chip.** With heavy extra work, the frame rate fell to 25 while the reported GPU time went down. The phone's own counters rose from 12% to 99% busy, so they are used instead.

## How to repeat it

`client/android/phone-test.sh` runs each part, and saves the details in `runs/phone-test/`, which is not in git.
