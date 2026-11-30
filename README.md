# Blink

[![Release](https://github.com/rijkvp/blink/actions/workflows/release.yml/badge.svg)](https://github.com/rijkvp/blink/actions/workflows/release.yml)

Blink is a program that helps you to remember to take breaks (and blink your eyes) while using the computer.

## Features

- ⏰ Configure multiple timers with different intervals.
- 🔔 Get a notification and play a sound when its time to take a break.
- ⌨️ Have timers automatically pause or reset when you are AFK.

## Installation

You can download the latest binaries from [GitHub releases](https://github.com/rijkvp/blink/releases).

## Usage

Run the `blinkd` daemon in the background.

You probably want the program to start automatically, on Linux, you can use the following systemd user service (place it in `/.config/systemd/user`):

```ini
[Install]
WantedBy=default.target

[Service]
Type=simple
# change this to your install location
ExecStart=%h/.local/bin/blinkd

[Unit]
Description=blinkd - break timer daemon
After=default.target
```

Place this file in `~/.config/systemd/user/blinkd.service` and enable it with `systemctl --user enable blinkd --now`.
If you use the [Wayland backend](#wayland-backend) for input tracking, use the service described there instead.

The daemon can be controlled with the `blinkctl` program which has the following commands:

```text
Usage: blinkctl <COMMAND>

Commands:
  status  Get status of current timers
  toggle  Toggle the timer
  reset   Reset all timers
  help    Print this message or the help of the given subcommand(s)
```

## Configuration

When no config file is found a default `blink.yaml` config file will be generated like the one below at `~/.config/blink/blink.yaml`. A different config file can optionally be specified using the `--config` flag.

```yaml
timers:
- interval: 00:20:00 # timers defined at the top take priority if intervals overlap
  initial_delay: 01:00:00 # will notify every 20 minutes after one hour
  notification:
    title: Take a break!
    descriptions:
    - You've been at your screen for {}. Time for a short walk or a stretch!
    timeout: 0 # seconds to display the notification (0 never expires the notification)
- interval: 20:00 # will notify every 20 minutes
  notification:
    title: Microbreak
    descriptions:
    - Look away from your screen for 20 seconds.
    - Roll your shoulders and stretch your neck.
    - Stand up and change your posture.
    timeout: 10
startup_notification: true # show a notification at startup to indicate it is running
```

Optionally, you can play a sound (OGG file) or run a command when the timer is over. For example:

```yaml
timers:
- interval: 01:00:00
  sound: /path/to/mysound.ogg
  command: loginctl lock-session
  notification:
    title: Take a break!
```

## Input tracking

Blink can automatically pause the timers after a short period of input inactivity (i.e. no keyboard or mouse input), and reset them after a longer one.
Input tracking can be enabled by adding the following section to `blink.yaml`:

```yaml
input_tracking:
  backend: wayland # (the default) or 'actived'
  pause_after: 00:30
  reset_after: 05:00
```

### `actived` backend

The bundled `actived` daemon reads keyboard and mouse events directly from the kernel,
so it works on any Linux system, including X11 and GNOME, where the Wayland backend is not available.
It must run as root to read these events. You can use the following systemd service:

```ini
[Unit]
Description=actived - activity daemon

[Service]
Type=simple
User=root
# change this to your install location
ExecStart=/usr/local/bin/actived

[Install]
WantedBy=multi-user.target
```

### Wayland backend

On Wayland, `blinkd` can ask the compositor directly through the [`ext-idle-notify-v1`](https://wayland.app/protocols/ext-idle-notify-v1) protocol, so no extra daemon is needed.
The Wayland backend is part of the `wayland` cargo feature, which is enabled by default.
This is supported by most compositors, including sway, Hyprland, niri, KWin (KDE Plasma), COSMIC and labwc, but notably not by GNOME (Mutter).

With version 2 of the protocol, only user input (e.g. keyboard and mouse input) count as activity.
Compositors that only support version 1 also count idle inhibitors, such as video playback, as activity.
`blinkd` logs a warning in that case.

If you use this backend, `blinkd` needs `WAYLAND_DISPLAY` in its environment.
The simplest way to get this is to let your compositor start `blinkd`, so it inherits the environment, e.g. for niri:

```kdl
spawn-at-startup "blinkd"
```

or for Hyprland:

```ini
exec-once = blinkd
```

or for sway:

```text
exec blinkd
```

Alternatively, run it as a systemd user service that is part of the graphical session:

```ini
[Unit]
Description=blinkd - break timer daemon
PartOf=graphical-session.target
After=graphical-session.target

[Service]
Type=simple
# change this to your install location
ExecStart=%h/.local/bin/blinkd

[Install]
WantedBy=graphical-session.target
```

Systemd-integrated sessions (e.g. KDE Plasma, niri started with `niri-session`, or [uwsm](https://github.com/Vladimir-csp/uwsm))
export `WAYLAND_DISPLAY` to systemd and start `graphical-session.target` automatically.
Otherwise, `graphical-session.target` is never reached, so enabling the service is not enough.
Instead, run `systemctl --user import-environment WAYLAND_DISPLAY` and then `systemctl --user start blinkd`
from your compositor's startup config.
