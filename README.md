# Pausetrim

A tiny native macOS menu bar app that reminds you to do some exercises while you are working at the keyboard. Written in Rust, builds from the terminal without Xcode.

*Pausetrim* is Norwegian for the short exercise breaks you take during the working day.

<p align="center">
  <img src="docs/reminder.png" width="420" alt="The reminder popup">
  <img src="docs/settings.png" width="420" alt="The settings window">
</p>

## How it works

- Pausetrim lives in the menu bar and has no Dock icon.
- Once every hour it shows a reminder with a suggested exercise, but only if you have pressed a key within the last 30 minutes. Both intervals are configurable.
- If you have been away from the keyboard for longer than the activity window, you have already had your break, so the countdown starts over when you come back. Time with the Mac asleep counts as being away.
- The reminder floats above your other windows and never takes keyboard focus, so it does not swallow what you are typing and cannot be dismissed by accident. Close it with **Done!** or postpone it with **Snooze**.
- The interface is in Norwegian or English, following the system language.

Keyboard activity is read from the system's "seconds since the last key press" counter. Pausetrim needs no Accessibility or Input Monitoring permission, never sees which keys you press, and makes no network connections.

## Install

Download `Pausetrim.zip` from the [latest release](https://github.com/janhoy/pausetrim/releases/latest), unzip it and move `Pausetrim.app` to `/Applications`.

The app is not notarized by Apple, so macOS will refuse to open it the first time. Either right-click the app, choose **Open** and confirm, or remove the quarantine flag:

```bash
xattr -dr com.apple.quarantine /Applications/Pausetrim.app
```

## Build from source

You need [Rust](https://www.rust-lang.org/tools/install) and the Xcode Command Line Tools (`xcode-select --install`). Xcode itself is not needed.

```bash
git clone https://github.com/janhoy/pausetrim.git
cd pausetrim
scripts/bundle.sh --install
open /Applications/Pausetrim.app
```

`scripts/bundle.sh` builds `target/Pausetrim.app`. Options:

| Option | Effect |
| --- | --- |
| `--install` | Also copy the app to `/Applications`, replacing a running copy |
| `--universal` | Build for both Apple silicon and Intel (needs both rustup targets) |

## Settings

Choose **Settings…** from the menu bar icon.

| Setting | Default | Meaning |
| --- | --- | --- |
| Remind me every | 60 minutes | How often to show the reminder while you are active |
| Only with keyboard activity in the last | 30 minutes | The activity window |
| Snooze for | 10 minutes | How long the **Snooze** button postpones the reminder |
| Launch at login | off | Start Pausetrim when you log in (macOS 13 or later) |
| Play a sound with the reminder | on | A quiet chime when the reminder appears |

The settings are stored in the macOS user defaults, so they can also be changed from a terminal:

```bash
defaults write io.github.janhoy.pausetrim reminderIntervalMinutes -int 45
```

The keys are `reminderIntervalMinutes`, `activityWindowMinutes`, `snoozeMinutes` and `soundEnabled`.

## Development

```bash
cargo test                           # unit tests for the scheduling logic
cargo run -- --show-reminder         # open the reminder right away
cargo run -- --show-settings         # open the settings window right away
```

`--snapshot=DIR` together with the flags above writes PNG images of the open windows to `DIR` and quits, which is how the screenshots in `docs/` are made. Launch at login is only available when running from the app bundle.

The source is small:

| File | Contents |
| --- | --- |
| `src/scheduler.rs` | The reminder state machine, free of UI and system calls, with tests |
| `src/activity.rs` | Seconds since the last key press |
| `src/config.rs` | Settings in the user defaults |
| `src/main.rs` | App delegate, menu bar item and timer |
| `src/reminder.rs`, `src/settings.rs` | The two windows |
| `src/strings.rs` | Norwegian and English text, including the exercises |
| `scripts/bundle.sh` | Packages the binary as `Pausetrim.app` |

To release a new version, update `version` in `Cargo.toml` and push a tag such as `v0.2.0`. GitHub Actions builds a universal app and attaches it to a release.

## License

[Apache License 2.0](LICENSE)
