# Orbit Rack

![Orbit: the core, panel, dock and applications of the shell](images/orbit.png)

**Orbit Rack** is a desktop for Linux written in **Rust**: the full set of
Orbit components — a Wayland compositor, a panel and a dock, and the
everyday applications around them — designed to look and behave as one.
It is part of the [JUX](https://github.com/julas23/jux) desktop suite.

## Your computer, yours again

**No data held hostage. No tracking. No telemetry.**

- **Your data is yours.** Files stay on your disk, settings in plain YAML,
  passwords in your own keyring. No account to create, no cloud to depend
  on, nothing locked in a format only Orbit reads: leave whenever you like,
  and take everything with you.
- **Nobody watches.** No usage statistics, no advertising identifier, no
  crash report sent behind your back. There is no Orbit server that learns
  what you do. Orbit-Pathfinder blocks ads and trackers and strips tracking
  parameters from links.
- **You decide.** Updates come when you ask for them or as you set them,
  and an AI agent does only what you allow, with a key that stops it.
- **You can check.** All of Orbit is free software (GPL): the code is here.

What does go out is what you use: updates from the apt repository, the
weather (asked of Open-Meteo; the place you choose is kept only on your
computer, Orbit never receives it, and without one wttr.in finds it from
your address), the live Earth wallpaper's clouds, the browser's block lists,
and the AI agent, calendars and services you connect. Firefox comes
with Mozilla's telemetry and studies turned off; other makers' applications
follow their own policies.

## Status

> **Status:** **Orbit 1.2.1** (December 2026), in daily use. **orbit-core** is the only session on the author's machines,
> taking the screen at boot (DRM/KMS), with several monitors and XWayland
> for X programs, behind its own login and lock screen (orbit-greet), with
> switching between users. It hosts the panel, the dock and every
> application below, all working, and orbit-aigent, the voice layer for
> coding agents. **Orbit-Settings** covers every setting of a desktop
> (network, Bluetooth, sound, power, appearance, input, users, printers,
> updates, boot and snapshots, accessibility, devices, services). Orbit is
> packaged as `.deb` and served from its own apt repository, the first step
> of **Orbit Linux**, the Debian-based distribution built around it: its
> live ISO (**1.2.1**, [download](https://rationalazimuth.com/orbit/))
> installs it. Every install has its own firewall (**orbit-firewall**) and
> a catalogue of services switched on and off from Settings or `orbitctl
> services`. The remote edition (**orbit-remote-server** with
> **orbit-local-station**) streams a session to a browser or to stations
> booted from the network (PCs and a Raspberry Pi 4 have done it), one
> client at a time.
>
> **New in 1.2:** login with **Active Directory** accounts
> (**orbit-domain**), set up in Orbit-Settings; the **AI agents** page,
> with what an agent may do and Claude Code and Codex connected with a
> click; Orbit-Read no longer closing on a Markdown file with a wide table;
> Orbit-Settings opening at once on a machine without Bluetooth.
> **1.2.1** turns off Firefox's telemetry and studies, and stops asking the
> domain for sudo rules it does not use. From the next version on, the
> system's name shows the whole version (this one says "Orbit Linux 1.2").
>
> **Also recent:** **Orbit-MCP**, the desktop for an AI agent
> (Claude Code, or any that speaks MCP) as the Chrome extension gives it a
> browser: it sees the screens, clicks, types, arranges the windows and
> reads them through their accessibility tree, behind an orange frame the
> user stops with Mod+Shift+Escape. Also a system monitor (**Orbit-Monitor**),
> recording the screen as video (Orbit-Blink), presentation and focus
> modes for the session, `orbitctl health`, the panel and the dock
> restarted when they crash, the installed applications found by a few
> letters in Orbit-Run, open applications marked on the dock, Orbit-Play
> seen by the media keys (MPRIS) and going on where it stopped,
> Orbit-Read reopening a PDF at its page, the desktop's context and answer
> profiles in Orbit-Aigent, the link's numbers on the station, and a
> headless orbit-core, the first piece of several sessions on one server.
>
> **Next:** Orbit's own installer (**orbit-install**, its root half done),
> the network services of Orbit Linux, and the remote edition serving
> several people from one server
> ([`docs/PLANO-MULTISESSION.md`](docs/PLANO-MULTISESSION.md)). What is
> open, in order: [`docs/pending.md`](docs/pending.md). Configuration and
> APIs may still change.

## Features

What Orbit does today; each component has its section below.

### Desktop and windows

- Wayland compositor of its own (orbit-core), started at boot straight on the graphics card; X programs through XWayland.
- Tiling in columns, master and stack, monocle or bsp, chosen per workspace; floating windows, dialogs and scratchpads.
- Workspaces shared by every monitor, laid out as a grid; three-finger swipe, Alt+Tab and window cards.
- Several monitors: placed, turned, scaled (fractions too), variable refresh, ICC calibration curves.
- Wallpapers: pictures, colours, videos, GIFs and animated GPU scenes (aurora, galaxy, black hole, the sky and the Earth as they are now), some moving with the sound.
- Presentation and focus modes; idle lock, screen off and suspend.
- Every shortcut in keys.yaml, window rules, and a sway-compatible IPC with orbitctl for scripts.

### Panel, dock and notifications

- Panel of independent modules edited in place: menu, windows, clock and world clocks, calendar with agenda (iCalendar), weather and forecast, tray, volume, brightness, network, Bluetooth, battery, keyboard, monitors, spectrum and media, processor, memory, graphics, network and disk graphs, session.
- Dock with groups, unread counts, open applications marked, AppImages added by dropping them.
- Notification centre grouped by application, with do not disturb.
- Orbit-Run: a command, or a few letters of an application, from Mod+R.

### Login, accounts and security

- One login and lock screen, through PAM, unlocking the keyring; switching between users.
- Active Directory: domain accounts log in with their own password, by group, with administrators by group (orbit-domain, SSSD and Kerberos), set up in Settings.
- Encrypted /home (LUKS2) opened by the user's password, with a recovery key.
- Administrator and keyring prompts in the same look.
- Orbit-Safe: passwords and one-time codes (TOTP) behind authentication.
- Firewall on every install: incoming connections dropped, a file per service.

### Settings

- One window with a search over pages and options: network, Wi-Fi, WireGuard, Bluetooth, sound, power, monitors, appearance, wallpaper, keyboard, mouse and touchpad, windows, shortcuts, panel, dock, notifications, default applications and startup.
- Users and groups, the domain, lock screen, privacy, date and time, region and language.
- Updates, network drives, storage, printers and scanners, devices and firmware, boot, snapshots and going back to one, services.
- AI agents: what they may do on the desktop, and Claude Code and Codex connected with a click.
- Accessibility: sticky, slow and bounce keys, mouse keys, magnifier, visual bell, screen reader, on-screen keyboard.
- Every configuration file is YAML, checked before it is saved; English and Portuguese.

### Applications

- Orbit-Files: three views, tabs, two panes, preview, search, bulk rename, archives, custom actions, SMB, SFTP, FTP and WebDAV.
- Orbit-Pathfinder: private browser with a sidebar of services, each with its own storage; ads and trackers blocked.
- Orbit-Edit: several cursors, folding, language servers, git marks, search in the folder, split view, Markdown preview, a terminal.
- Orbit-Term: the prompt fixed on top, output that never wraps, the last 50 results kept.
- Orbit-Read: PDF (outline, search, night mode, printing), Markdown and plain text.
- Orbit-View: images of every common format, decoded in a sandbox, with EXIF and slideshow.
- Orbit-Play: video and audio, subtitles, media keys, resuming where a file stopped, Flash through Ruffle.
- Orbit-Blink: captures of the screen, a window or an area, and recording as video.
- Orbit-Clip: clipboard history of text and images, with search.
- Orbit-Calc: standard, scientific, financial (HP-12C) and IPv4 subnets.
- Orbit-Monitor: what runs, by application, and what it uses.

### AI agents

- Orbit-MCP: an agent (Claude Code, Codex, or any that speaks MCP) sees the screen, uses the pointer and the keyboard, reads windows and opens applications.
- Always under the user's control: an orange frame while it acts, Mod+Shift+Escape to stop it, nothing on a locked screen or at a password prompt, and permissions in Settings.
- Orbit-Aigent: talking to Claude Code with a wake word, local speech recognition and speech, and spoken confirmation of changes.

### Remote access

- The session streamed over WebRTC to a browser or to a station, with sound, keyboard, mouse and gamepads; one client at a time.
- Encoded on the GPU (VA-API, NVENC) or by x264; pairing by a code.
- Stations booted from the network, with nothing installed: PCs and the Raspberry Pi 4.

### Distribution

- Debian 13 underneath: its kernel, drivers and security updates.
- Every component a .deb in a signed apt repository, synced every night with what it depends on.
- Live ISO that installs offline: btrfs with snapshots, systemd-boot with unified kernel images (GRUB on BIOS machines), zram; an existing /home is never erased.

## The rack

| Component | What it is | Status |
| --- | --- | --- |
| **orbit-core** | The compositor, built on [Smithay](https://github.com/Smithay/smithay): takes the screen (DRM/KMS, libinput, libseat), runs nested, or headless for the remote edition; tiles windows (columns, master, monocle, bsp), floating windows and dialogs, workspaces shared by every monitor, rounded corners and shadows, Mod+drag to move and Mod+right-drag to resize, Alt+Tab and the window cards, fullscreen, idle lock, animated wallpapers, presentation and focus modes, accessibility, XWayland for X programs, shortcuts in `keys.yaml`, a sway-compatible IPC; hosts the panel and dock | **in daily use** |
| **orbit-greet** | Login and lock screen, one layer of the core: launched by it as its only privileged client, password through PAM (unlocking the keyring too); black while locked, the screen "opening its eyes" when unlocked; keyboard, network and battery, power buttons, the list of users | **working** |
| **orbit-login** | A small root service in place of a display manager: opens the default user's session, locked, at boot, and switches between users, the other session loading behind the lock | **working** |
| **orbit-domain** | Active Directory accounts on the machine, by group, through SSSD: joined, changed and left from Orbit-Settings or `orbit-domain` | **working** |
| **orbit-polkit** | The polkit authentication agent, in the greet's look | **working** |
| **orbit-prompter** | The keyring's password prompts (gnome-keyring), in the greet's look, in place of gcr-prompter | **working** |
| **orbit-run** | Type a command and run it (Mod+R), or a few letters of an installed application to open it: Tab completes programs then files, history | **working** |
| **orbit-panel** | Panel with independent modules (clock, calendar, weather, tray, windows…), edited in place on a grid | **working** |
| **orbit-dock** | Application launcher dock: open applications marked, a click going to their window; AppImages added by dropping them | **working** |
| **orbit-notify** | Notification server in place of dunst: bubbles, a centre grouped by app, do not disturb, the panel's bell | **working** |
| **orbit-view** | Universal image viewer: every format in a sandbox, zoom, thumbnails, EXIF, slideshow | **working** |
| **orbit-read** | PDF, Markdown and plain-text reader: outline, thumbnails, search, night mode; a PDF reopens at its page | **working** |
| **orbit-files** | File manager: Yazi's speed, three views, two panes, preview, search in subfolders and contents, undo, bulk rename, templates, actions, archives, network, as administrator | **working** |
| **orbit-play** | Video and audio player for practically every format, and Flash movies through Ruffle; MPRIS for the media keys, and going on where a file stopped | **working** |
| **orbit-pathfinder** | Private web browser on WebKitGTK: a sidebar of services in groups (Wavebox's layout), each in storage of its own, unread counts (Ferdium recipes) and notifications, EasyList/EasyPrivacy blocking, idle services hibernated, tracking parameters stripped, no telemetry | **working** |
| **orbitctl** | Commands and queries to orbit-core (and sway), as `swaymsg`: `orbitctl workspace number 2`, `orbitctl -t get_tree`; `orbitctl health` for the session's state, `orbitctl services` for the services | **working** |
| **orbit-settings** | Every setting of the desktop in one window with a search: network and Wi-Fi, WireGuard, Bluetooth, sound, power, monitors, wallpaper, appearance, keyboard, mouse, windows, shortcuts, panel and dock, notifications, default apps, users, the domain, AI agents, privacy, lock screen, updates, drives, printers, boot and snapshots, accessibility, devices, services, and a checked YAML editor | **working** |
| **orbit-firewall**, **orbit-services** | Incoming connections dropped on every install (nftables, the `inet orbit` table only); the catalogue of services, switched on, off and removed through a small root helper under polkit; `orbitctl services` in a terminal | **working** |
| **orbit-wallpaper** | A video or an animated GIF as the wallpaper of every monitor, decoded on the GPU, paused when it cannot be seen | **working** |
| **orbit-aigent** | Voice layer for coding agents (Claude Code; Codex CLI, Gemini CLI, OpenCode and Kimi Code to come): a wake word, Whisper (speech-to-text), Piper (text-to-speech), a local voice (Gemma 3 in llama.cpp) for conversation, spoken confirmation of changes, the desktop's context with each request, answer profiles; the panel's sphere | **working** |
| **orbit-mcp** | The desktop for an AI agent over MCP (Claude Code, or any MCP client), as the Chrome extension gives it a browser: screenshots, the pointer and the keyboard, the windows, applications, what a window holds through its accessibility tree; an orange frame while it acts, Mod+Shift+Escape to stop it, nothing at a locked screen or a password prompt | **working** |
| **orbit-clip** | Clipboard history for Wayland and XWayland: text and images, search | **working** |
| **orbit-blink** | Screen capture: the whole screen, the current window or a selected area; recording the screen as video (Mod+Alt+R) | **working** |
| **orbit-monitor** | System monitor: what runs, grouped by application, with its processor and memory use; ending a program | **working** |
| **orbit-calc** | Calculator: standard, scientific, financial (HP-12C) and IPv4 subnet profiles | **working** |
| **orbit-edit** | Text and code editor: several cursors, column selection, indent guides and folding, folder sidebar, session | **working** |
| **orbit-term** | Terminal with the prompt fixed on top (date, exit code, git status, directory) and Tab completion; each output fills a box that never wraps, the last 50 that worked kept in a list; interactive programs run in a real terminal (VTE) | **working** |
| **orbit-safe** | The keyring's passwords (Secret Service, in place of Seahorse) and one-time codes (TOTP), opened with what `/etc/pam.d/orbit-safe` asks: the password, a fingerprint, the face, a code | **working** |
| **orbit-remote-server**, **orbit-local-station** | The remote edition: the session streamed over WebRTC to a browser or a station booted from the network, one client at a time (see [below](#orbit-remote-server-and-orbit-local-station)) | **working** |
| orbit-install | Orbit Linux's own installer, started from the Live: its root half (`orbit-install-backend`) and the install steps it shares with debian-installer are done, the screen is next | in progress |

Orbit is its own code. Existing desktops and compositors are studied as
references; where orbit-core takes code from one (cosmic-comp, niri, anvil,
sway), the file says where it came from and keeps that project's licence —
code from cosmic-comp is GPL-3.0-only, so the orbit-core binary is too, while
the rest of Orbit stays GPL-3.0-or-later (see `docs/PLANO-CORE.md`, section 9).

## Screenshots

| | |
| --- | --- |
| ![The desktop: orbit-core with the panel and the dock](screenshots/Desktop.png) | ![Windows tiled by orbit-core](screenshots/tiled.png) |
| The desktop | Tiled windows |
| ![orbit-term](screenshots/orbit-term.png) | ![orbit-edit](screenshots/orbit-edit.png) |
| orbit-term | orbit-edit |
| ![orbit-pathfinder](screenshots/orbit-pathfinder.png) | ![orbit-play](screenshots/orbit-play.png) |
| orbit-pathfinder | orbit-play |
| ![orbit-calc](screenshots/orbit-calc.png) | |
| orbit-calc | |

## Progress

Every component of Orbit. **Progress** is how much of what is planned for it
is built; **functional** is how much of what is built works in daily use.
Both go from red (0%) to green (100%) in ten steps. **Version** is the
version number with its stage: ![Pending](https://img.shields.io/badge/P%20Pending-ffffff), ![Alpha](https://img.shields.io/badge/A%20Alpha-007ec6), ![Beta](https://img.shields.io/badge/B%20Beta-dfb317), ![Sigma](https://img.shields.io/badge/S%20Sigma-4c1).

### Session and compositor

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| **orbit-core** | The compositor | ![50%](https://img.shields.io/badge/50%25-fee08b) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-greet** | Login and lock screen | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-login** | Sessions on the seat, user switch | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-domain** | Active Directory login | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-polkit** | polkit agent | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-prompter** | Keyring prompts | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-run** | Command line (Mod+R) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbitctl** | Commands to the compositor | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-ipc** | i3/sway IPC protocol | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-protocols** | Private Wayland protocols | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![100%](https://img.shields.io/badge/100%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

### Shell

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| **orbit-panel** | The panel | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-dock** | The dock | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-notify** | Notification server | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-settings** | Every setting of the desktop | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![75%](https://img.shields.io/badge/75%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-wallpaper** | Video wallpaper | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-common** | Configuration, CSS, backends | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-app** | Shared startup, icons, theme, i18n | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-audio** | Sound as bars (panel, aigent) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-markdown** | Markdown in a GTK text view | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-backend-wayland** | layer-shell backend | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-backend-x11** | X11 backend (EWMH, struts) | ![70%](https://img.shields.io/badge/70%25-d9ef8b) | ![70%](https://img.shields.io/badge/70%25-d9ef8b) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

### Panel modules

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| `menu` | Application menu | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `windows` | Open windows | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `clock` | Date, time, world clocks | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `calendar` | Month grid, the agenda (iCalendar) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `weather` | Current conditions | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `forecast` | Next days | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `tray` | System tray | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `brightness` | Backlight / DDC | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `volume` | Output volume | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `workspaces` | Areas | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `network` | Connection | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `keyboard` | Layout | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `battery` | Charge | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `session` | Power, log out, session modes | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `notifications` | The bell | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `bluetooth` | Devices | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `monitors` | Monitor layout | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `spectrum` | Audio spectrum, media buttons | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `aigent` | Orbit-Aigent's sphere | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `cpu, ram, gpu, lan` | Graphs | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| `disk` | Usage pie | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

### Applications

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| **orbit-calc** | Calculator | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![95%](https://img.shields.io/badge/95%25-1a9850) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-clip** | Clipboard history | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-blink** | Screen capture and recording | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-view** | Image viewer | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-read** | PDF, Markdown, text reader | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-play** | Video and audio player | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-edit** | Text and code editor | ![75%](https://img.shields.io/badge/75%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-files** | File manager | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-term** | Terminal | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-pathfinder** | Web browser | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-aigent** | Voice layer for coding agents | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-mcp** | The desktop for an AI agent (MCP) | ![60%](https://img.shields.io/badge/60%25-ffffbf) | ![75%](https://img.shields.io/badge/75%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-safe** | Passwords and TOTP codes | ![50%](https://img.shields.io/badge/50%25-fee08b) | ![50%](https://img.shields.io/badge/50%25-fee08b) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-monitor** | System monitor | ![60%](https://img.shields.io/badge/60%25-ffffbf) | ![70%](https://img.shields.io/badge/70%25-d9ef8b) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

### Orbit Linux

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| **Packages (.deb)** | `distro/build-debs.sh`, metapackages, defaults, fonts, Ruffle | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **apt repository** | aptly on the web server, nightly sync | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **Builds** | The debs and the ISO built in Debian 13 containers on a build machine at home (GitHub keeps only the code) | ![60%](https://img.shields.io/badge/60%25-ffffbf) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-firewall** | nftables, incoming dropped, a file per service | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![90%](https://img.shields.io/badge/90%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-services** | The services' catalogue, its root helper, `orbitctl services` | ![30%](https://img.shields.io/badge/30%25-fdae61) | ![85%](https://img.shields.io/badge/85%25-66bd63) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-studio** | ArtCraft metapackage | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-install** | The installer | ![20%](https://img.shields.io/badge/20%25-f46d43) | ![10%](https://img.shields.io/badge/10%25-d73027) | ![0.0.0 P](https://img.shields.io/badge/0.0.0%20P-ffffff) |
| **ISO** | Live ISO that installs (debian-installer), systemd-boot + UKIs, btrfs, encrypted /home, Plymouth; 1.2.1 published | ![70%](https://img.shields.io/badge/70%25-d9ef8b) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

### Remote edition

| Component | What it is | Progress | Functional | Version |
| --- | --- | :-: | :-: | :-: |
| **orbit-remote-server** | orbit-core's sharing layer: the session streamed (Rust + Slint), one client at a time; x264 where the GPU does not encode | ![45%](https://img.shields.io/badge/45%25-fee08b) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |
| **orbit-local-station** | The station: the server's session on a console, booted over the network (LTSP), x86 and Raspberry Pi 4; the link's numbers over the video | ![55%](https://img.shields.io/badge/55%25-fee08b) | ![80%](https://img.shields.io/badge/80%25-a6d96a) | ![1.2.1 S](https://img.shields.io/badge/1.2.1%20S-4c1) |

## Principles

- **Native and event-driven.** Data arrives by events — compositor IPC,
  D-Bus, PipeWire, kernel notifications — or internal timers. Nothing polls by
  spawning processes. The whole panel idles at about 0.1% of a CPU core.
- **Independent, optional modules.** Every part of the panel can be turned on,
  off and reordered in its configuration file.
- **Content always upright.** Text and icons are never rotated, whatever edge
  the panel is on: moving the panel changes how its content is arranged, not
  which way it faces.
- **Themeable with CSS.** The look is GTK CSS, on top of a built-in theme,
  reloaded live when saved.
- **One process per surface.** The panel and the dock run separately, so a
  crash in one leaves the other running.
- **Follows the system.** Light or dark and the accent colour come from the
  desktop (XDG portal) and switch live; the language comes from the locale.

## Orbit-Core

The compositor and the session. Windows tile side by side in columns —
Mod+right-drag moves the line between two — or, workspace by workspace
(`layout`, Mod+Ctrl+Space for the next), as master and stack, one at a time
(monocle) or splitting each other's place (bsp); dialogs float over their
parent, and named scratchpads come and go over the workspace in front, as
sway's. Workspaces are shared by every monitor, and laid out as a grid of
areas walked with Ctrl+Alt+arrows or a three-finger swipe. Shortcuts live
in `~/.config/orbit/keys.yaml`, a combination to an IPC command (`none`
removes one); the defaults, Mod being the Super key:

| Key | | Key | |
| --- | --- | --- | --- |
| Mod+Return | terminal | Mod+Space | launcher |
| Mod+R | run a command | Mod+L | lock |
| Mod+Q, Mod+Shift+Q | close, kill | Mod+F | fullscreen |
| Mod+Shift+Space, Mod+Esc | float or tile | Mod+↑ ↓ | maximize, restore |
| Mod+← → | snap to a half | Alt+arrows | focus that way |
| Mod+Ctrl+arrows | move that way | Ctrl+Alt+arrows | next area |
| Alt+Tab, Alt+Shift+Tab | windows of the workspace, of all | Mod+Tab | the window cards |
| Mod+1…0 | workspace | Mod+Shift+1…0 | move to workspace |
| Mod+drag | move a window | Mod+right-drag | resize it |
| Mod+Ctrl+Space | next layout | Mod+A | Orbit-Aigent: listen, cancel |
| Mod+Alt+P | presentation mode | Mod+Alt+F | focus mode |
| Mod+Alt+R | record the screen (again: stop) | Mod+Shift+E | end the session |
| Mod+Alt+8, Mod+Alt+= / − | magnifier: on or off, in, out | Mod+Alt+S | screen reader |
| Mod+Shift+Escape | stop the AI agent (again: let it act) | | |

Each monitor can be placed, turned and scaled (fractions too) in
`core.yaml`'s `outputs:`, or for the session by wlr-randr, kanshi and the
like (wlr-output-management); variable refresh (`adaptive_sync`) and an ICC
profile's calibration curves are set there too. Screens are shared through
the portal (xdg-desktop-portal-wlr, `orbit-portals.conf`). Without input
the session locks (`idle_lock`), the monitors switch off (`idle_off`) and
the machine may suspend (`idle_suspend`, on mains and on battery apart);
a fullscreen window, or a program asking through idle-inhibit or
`org.freedesktop.ScreenSaver` (a video playing in a browser or mpv), holds
them back.

Under the windows, the core draws the wallpaper itself, as light as feh: a
picture or a colour, per monitor or for all (`wallpaper:` in `core.yaml`);
or a scene in motion, drawn as a GPU shader (`wallpaper.effect`): aurora,
ink, facets, fire, water, borealis, stars, rain, nebula, galaxy, Orbit's
mark alive (`logo`), a spectrum analyser as a sphere (`scope`), a black
hole (`blackhole`), a beach at night (`beach`), the sky outside now with
the Sun, the Moon and the weather (`sky`), or the Earth with day and night
as they are and the clouds the satellites last saw (`earth`); with
`wallpaper.sound` the effects move with what the speakers play. Or a
video, played by Orbit-Wallpaper. Effects and videos stop while they
cannot be seen: locked, under a fullscreen window, on battery with
`effects: auto`. A right click on the bare wallpaper opens the desktop menu
(`desktop_menu`, Orbit-Settings' by default).

Floating windows cast a shadow (`shadows: floating|all|none`), new windows
fade in (`animations`), and both go on battery with `effects: auto`.
**Session modes** (`session_mode`, Mod+Alt+P / Mod+Alt+F, or the panel's
session module): *presentation* turns every effect off, keeps the screen on
and holds notifications back; *focus* holds notifications back.
**Accessibility** is the core's own: sticky, slow and bounce keys, mouse
keys, the magnifier and a visual bell (`accessibility:` in `core.yaml`,
or Orbit-Settings).

A watchdog ends a core whose loop stops turning, so the console comes back
instead of a frozen screen; `orbit-core --check` reads `core.yaml` and says
what is wrong in it; `orbit-core --headless` runs a core with no screen and
no seat, on a GPU's render node, drawn only for the remote edition.

It speaks what the common compositors speak, so their tools work on it:
foreign-toplevel (Waybar's taskbar, nwg-dock), wlr-gamma-control (night
light: gammastep, wlsunset), ext-idle-notify (swayidle), idle-inhibit,
ext-session-lock (swaylock, hyprlock: the core's own lock, with their
surfaces in the greet's place), wlr-screencopy (grim, Orbit-Blink),
wlr-data-control (clipboard managers), virtual keyboard and pointer (given
only to orbit-remote-server, orbit-mcp and the on-screen keyboards wvkbd and
squeekboard), xdg-activation, fractional-scale, cursor-shape,
pointer-constraints and relative-pointer (games, Blender),
keyboard-shortcuts-inhibit (VMs, remote desktops), text-input-v3 and
input-method-v2 (fcitx5, ibus) — with no input method running, the core
composes dead keys itself (the locale's table and `~/.XCompose`) for
programs that type through text-input, as GTK 4.20 no longer does —
xdg-foreign, presentation-time and
security-context (a sandbox sees none of the privileged globals). Window
rules (`rules:`, as sway's `for_window`) float a window, send it to a
workspace, size and place it; touchpads and mice (tap, natural scrolling,
speed, disable while typing…) are set in `core.yaml` and applied when
plugged in.

## Orbit-Panel

A column (or row) of independent modules, anchored to a screen edge.

| Module | Shows | Source |
| --- | --- | --- |
| `menu` | Application menu button | — |
| `windows` | Open windows: app name and icon, area colour, focus, minimized; menu to minimize, maximize, send to an area, close. Ordered by area, then monitor and window position, top to bottom and left to right | sway IPC |
| `clock` | Date, local time with zone, a minute "hourglass" that empties, up to four world clocks | internal timer |
| `calendar` | Month as a 7 × 6 grid, weekends and today highlighted; a click opens the agenda, the whole month with the events of the calendars listed in `modules/calendar.yaml` (iCalendar links: Google, Outlook, read only); right click: refresh, the calendars, the first day of the week, the time zone | internal timer, iCalendar |
| `weather` | Current conditions, min/max, sun and moon, humidity and wind | wttr.in + Open-Meteo |
| `forecast` | The next days | same as `weather` |
| `tray` | System tray (StatusNotifierItem), with application menus | D-Bus |
| `brightness` | Backlight, or an external monitor over DDC/CI | kernel + logind / ddcutil |
| `volume` | Default output volume and mute | PulseAudio protocol (PipeWire) |
| `workspaces` | Global areas, shared by all monitors | sway IPC |
| `network` | Connection name and IP/prefix; click: networking and Wi-Fi switches, the Wi-Fi networks in reach and the VPNs; right click: the connection editor | NetworkManager |
| `keyboard` | Layout language and variant; click: the next layout; right click: pick one; the wheel walks them | sway IPC |
| `battery` | Charge and uptime; click: the details and the power profile (power-profiles-daemon); right click: `manager` | UPower |
| `session` | Power off, reboot, log out — confirmed over a blurred screen; right click: the session mode (normal, presentation, focus), marked on the module while one is on | logind / sway, compositor IPC |
| `notifications` | The bell: unread count; click: the notification centre; right click: do not disturb, clear all | orbit-notify |
| `bluetooth` | Adapter and connected devices; connect and pair | BlueZ |
| `monitors` | How many monitors and where; arrange them by dragging, remembered by orbit-core | compositor IPC |
| `spectrum` | Audio spectrum, as CAVA draws it: a line, 12 bars, or thin gradient bars on a grid; below them, previous / play-pause / next for the player in use (`media:`), their tooltips saying what plays | PulseAudio protocol (PipeWire), MPRIS |
| `aigent` | Orbit-Aigent's sphere: its edge and its middle move with the sound, white waiting, red listening, yellow speaking; the agents' menu, yes / no while it asks | orbit-aigent |
| `cpu`, `ram`, `gpu`, `lan` | The last minute as a graph on a grid, with clock, temperature, swap, VRAM, rates | /proc, /sys (amdgpu) or nvidia-smi |
| `disk` | A pie of used (red) and free (blue) with total, used and free; listed once per filesystem | GIO |

**Clicks.** Every module answers the same way: a left click opens the quick
part (switches and shortcuts, in a popover), a right click the full one (the
module's own application or list), and the wheel steps through a value
(volume, brightness, keyboard layout).

**Layout.** A vertical panel is a grid of 30 px cells, four columns wide,
10 px apart (154 px in all). Each module comes in up to three sizes —
**Mini**, **Normal** and **Full** — and takes a block of cells for it;
modules flow into the grid in order, the start part from the top, the end
part from the bottom, the centre part kept between them; the parts are
never drawn over one another, and stack from the top when they do not
fit. A horizontal panel is one line, each module in a *line*
form with the details in tooltips and popovers. The panel is edited in
place: a right click on an empty spot turns editing on, and modules are then
dragged, resized, moved between parts, added and removed, the result saved to
`panel.yaml`. `maintenance: true` draws the grid behind the panel.

## Orbit-Dock

A row of launchers on a screen edge, built from desktop files, in groups with
separators between them. Icons come from the icon theme or from the files the
desktop entries point to, loaded at display size. A launcher's menu has the
application's own actions and recent files, and an unread count shows on it
when the application announces one. Under orbit-core, an application with a
window open has a short bar under its icon, and a click goes to that window
(again: the next of its windows) instead of opening another; the menu's
"Open" still opens one. The dock is edited in place, as the panel: drag to
reorder, drop off to remove, add launchers and separators.

An AppImage — picked with "Add AppImage…" while editing the dock, or dropped
on it — needs nothing else: its icon is taken out of it and kept next to it,
and a desktop file that runs it is written to `~/.local/share/applications`.

## Orbit-Greet and Orbit-Login

Login and screen lock are one thing: the face of orbit-core's locked
state. The core launches **orbit-greet** as its only privileged client and
shows it, full screen on the monitor with the pointer, only while locked;
the password is checked by PAM (unlocking the keyring too), and the screen
"opens its eyes" over the wallpaper as it unlocks. Around the card: the
keyboard layout, the network and the battery in a corner, power off,
reboot and suspend below (their commands in `greet.yaml`). Wrong passwords
wait longer each time.

**orbit-login** is a small root service in the place of a display manager,
as greetd is. At boot it opens the default user's session on its console,
locked (`orbit-core --locked`), and opens it again when it ends. With more
than one person on the machine, the others are listed below the card:
choosing one opens their session behind this one, and their password shows
it. With orbit-local-station installed, the card also chooses where the
session runs — **Local** or **Remote** — as a display manager chooses a
desktop. With an encrypted `/home` (`home:` in `/etc/orbit/login.yaml`),
the session at boot is the greeter's, and the user's password opens the
volume, mounts `/home` and shows that user's session.

**orbit-domain** (a package of its own: `sudo apt install orbit-domain`)
lets the people of an Active Directory log in here with their own name and
password. The machine joins the domain through SSSD and adcli; one group
may log in, another may administer it (sudo and the administrator
prompts), and everyone else is refused. Accounts of the machine go on
working, with the domain out of reach too; the domain's then only if
`--offline DAYS` allows it. A session already open is not closed when its
account is disabled.

```sh
sudo orbit-domain join corp.example.com --user ADMIN --allow GROUP [--admins GROUP]
sudo orbit-domain leave
```

Orbit-Settings does the same in *Users and groups*.

**orbit-polkit** (the polkit agent) and **orbit-prompter** (the keyring's
password prompts, in place of gcr-prompter) ask in the same card.

## Orbit-Run

A line over the screen (Mod+R) where a command is typed and run: Enter runs
it through `sh -c`, detached, and closes; a program that does not exist is
said and the line stays. Tab completes the program from `$PATH`, then
files; ↑ ↓ walk the history. While one word is typed, the installed
applications that match it are listed under the line, the best six, found
by a few letters in any order close together, accents and case ignored
("regiao" finds "Região"): Enter opens the first, unless the word is a
program on the PATH, which Enter still runs; ↑ ↓ choose. Esc, a click
beside the card or Mod+R again close it; `orbit-run TEXT` opens with TEXT
typed.

## orbitctl

Commands and queries to orbit-core, as `swaymsg` is to sway (and it talks
to sway too): every action of the core is a command, so shortcuts and
scripts are just this. It finds the running core's socket by itself from a
console or over SSH.

```sh
orbitctl workspace number 3                  # a command
orbitctl -t get_tree                         # a query (-r: the raw JSON)
orbitctl -t subscribe -m '["window"]'        # events, as they come
orbitctl health [--json]                     # the session at a glance
orbitctl services [on|off|remove ID]         # Orbit-Settings' Services page, in a terminal
```

`orbitctl health` shows the core (its version, monitors and workspaces),
every Orbit component and what the session leans on (PipeWire, the
portals, XWayland…) with how long it has run, its memory and its processor,
the ones that should be running and are not, each YAML of `~/.config/orbit`
checked, and the last warnings and errors of Orbit's logs. It changes
nothing and needs no root.

## Orbit-Notify

The notification server (`org.freedesktop.Notifications`), in place of
dunst: bubbles in the screen's corner, and a centre on the right edge that
keeps them, grouped by application. Launching it again, or clicking the
panel's bell, shows or hides the centre; `orbit-notify toggle|dnd|clear`
tells the running server. How long a bubble stays by urgency, how many at
once, which programs are never kept: `~/.config/orbit/notify.yaml` (see
[`examples/orbit/notify.yaml`](examples/orbit/notify.yaml)); the history in
`~/.local/state/orbit/notify/`. Under orbit-core's presentation and focus
modes it holds the bubbles back (do not disturb), and goes back to what it
was when the mode ends.

## Orbit-Settings and Orbit-Wallpaper

**Orbit-Settings** is every setting of the desktop in one window, covering
what GNOME, KDE Plasma and XFCE offer (the plan:
[`docs/PLANO-SETTINGS.md`](docs/PLANO-SETTINGS.md)): its pages in groups
in a sidebar, with a search on top that finds options as well as pages.
Changes go where the system keeps them — `core.yaml` and `keys.yaml`
(the core reloaded at once), GSettings, NetworkManager, BlueZ, PipeWire,
logind, AccountsService, CUPS, snapper — and what needs root goes through
small helpers under polkit that take only typed, checked steps.

- **Daily use:** network, Wi-Fi and WireGuard tunnels, Bluetooth, sound,
  power and the battery, monitors (kept only when confirmed, back by
  themselves after 15 s otherwise), wallpaper (a picture, a colour, an
  animated effect or a video), appearance, keyboard, mouse and touchpad,
  windows and areas, shortcuts, panel and dock, notifications, default
  apps and startup, users and groups, the domain, AI agents, date and
  time, region and language.
- **The system:** updates (apt, unattended upgrades), network drives,
  storage and removable media, printers and scanners, privacy and
  location, lock screen, boot (systemd-boot's menu, Plymouth's theme,
  snapper's snapshots and going back to one), services and the firewall.
- **Advanced:** accessibility (sticky, slow and bounce keys, mouse keys,
  the magnifier, the screen reader, the on-screen keyboard, colour
  profiles), devices (Thunderbolt, graphics cards, rotation, firmware), and
  every YAML of `~/.config/orbit` edited as text, saved only once it reads.

`orbit-settings PAGE[/SECTION]` opens it on that page (an open one turns to
it); a right click on a panel module opens its page, and a right click on
the bare wallpaper runs `orbit-settings menu`, a small menu there.

**Orbit-Wallpaper** plays a video or an animated GIF as the wallpaper of
every monitor, for `wallpaper.video` in `core.yaml`: silent, looping
without a gap, decoded on the GPU where it can (VA-API, kept on the GPU
through GTK's GL path), fitted by `mode` (fill, fit, center, stretch). The
core starts it, pauses it while it cannot be seen and ends it; under it,
the core's own picture or colour shows around a video that does not fill
the monitor, and in its place if the file cannot be played.

## Orbit-Calc

A calculator with four profiles, one tab each; it always opens on the
standard one. The window has a fixed size, each profile's own, so tiling
compositors float it.

- **Standard** and **scientific**: type an expression — with the keypad or
  the keyboard — and see its value as you type; usual precedence,
  parentheses, desk-calculator percent (`200 + 10%` is 220), trigonometry in
  degrees or radians, logarithms, powers, roots, factorial.
- **Financial**: after the HP-12C — the 12c's keyboard and RPN stack, with its gold (f) and blue
  (g) functions: time value of money (n, i, PV, PMT, FV, BEGIN/END, 12×,
  12÷), amortization, simple interest, cash flows with NPV and IRR,
  depreciation (SL, SOYD, DB), bond price and yield, statistics and linear
  estimates, dates (DATE, ΔDYS, D.MY/M.DY) and the STO/RCL registers.
  Programming (P/R, R/S, GTO…) is not implemented.
- **IPv4 subnet**: an address with a prefix or mask in, its mask, wildcard,
  network, broadcast, host range and count, class, kind (private, CGNAT,
  loopback…) and binary form out.

Numbers follow the language: `1.234,5` in Portuguese, `1,234.5` in English.

## Orbit-Clip

A clipboard history. It runs in the background and keeps what is copied —
text and images, from Wayland and X11 (XWayland) applications alike — in a
history that survives restarts (`~/.local/share/orbit/clip/`). Launching it
again shows or hides the history: typing searches it, Enter or a click puts
an item back in the clipboard, ready for Ctrl+V; Delete removes one.

It can keep the clipboard and the primary selection (mouse selection,
middle-button paste) in sync, and leaves out what password managers mark as
secret. Options in `~/.config/orbit/clip.yaml` (see
[`examples/orbit/clip.yaml`](examples/orbit/clip.yaml)). It needs a
compositor with `wlr-data-control` (sway, Hyprland, river, labwc…).

In sway:

```
exec orbit-clip --background
bindsym $mod+v exec orbit-clip
```

## Orbit-Blink

Screen capture: the whole screen, the focused window, or an area chosen on a
frozen picture of the screens. Each capture is saved in `$HOME`, copied to the
clipboard, and shown on a card with a thumbnail and buttons to copy it again
(if something else was copied since) or save a copy elsewhere. Without a
mode it opens an options window (mode, delay, whether to include the
cursor). It needs a compositor with `wlr-screencopy` and a sway-compatible
IPC (for the layout of the screens and windows): orbit-core or sway. On
orbit-core it floats at its own size.

**Recording.** `orbit-blink record [screen|window|area]` (Mod+Alt+R on
orbit-core: the focused screen) records the screen as video, up to 30
frames a second, and the same command again stops it. The video is H.264 in
MP4 (VA-API, x264 or openh264, whichever is installed first), else VP8 in
WebM, saved in `$HOME` and shown on the same card. No sound yet.

```
bindsym Print       exec orbit-blink screen
bindsym Shift+Print exec orbit-blink area
bindsym $mod+Print  exec orbit-blink
bindsym $mod+Alt+r  exec orbit-blink record
```

## Orbit-Monitor

A system monitor that shows what runs by application rather than by
process: each row is an application (the topmost of its processes below
the session, so a terminal holds its shell and what runs in it, a browser
its helpers), with the installed application's name and icon, how many
processes, and its processor and memory use, read every two seconds. Enter
opens a row into its processes, each with a button to end it. The bar sums
the machine up (processor, memory, swap); Ctrl+F searches by name or
command line; "All users" shows everyone's processes; the headings sort by
processor, memory or name. Delete ends the application chosen (asked once
more first; with Shift, at once, by SIGKILL).

## Orbit-View

An image viewer. The image fills the window and the controls show while the
pointer moves. Opening an image lists its folder — arrow keys, the buttons or
a strip of thumbnails go through it, and the list follows files added or
removed there. The wheel or a pinch zooms around the pointer, dragging pans,
a double-click switches between fitted and actual size. It turns and mirrors
images and saves that into JPEG files (by changing only the orientation tag
when there is one) and PNG files; shows the file's and the camera's details
(EXIF: date, camera, exposure, place with a map link); plays animations and
slideshows (F5); copies the image; and sends files to the trash (Delete).

Every format is decoded by [glycin](https://gitlab.gnome.org/GNOME/glycin) —
the engine of GNOME's Loupe — each in a sandbox, so a malformed file can only
crash its loader: PNG, JPEG, GIF, WebP, AVIF, HEIC, JPEG XL, SVG, TIFF, QOI,
OpenEXR and more, as installed (`glycin-loaders`). Thumbnails share the
freedesktop.org cache with file managers. Options in
`~/.config/orbit/view.yaml` (see
[`examples/orbit/view.yaml`](examples/orbit/view.yaml)).

| Key | | Key | |
| --- | --- | --- | --- |
| ← → Space | previous, next | + − | zoom in, out |
| Home End | first, last | 0 1 | fit, actual size |
| R, Shift+R | turn right, left | H V | mirror |
| Ctrl+S | save the turn | Ctrl+C | copy |
| I | information | F5 | slideshow |
| F11 or F | full screen | Delete | to the trash |

## Orbit-Read

A reader for PDF, Markdown and plain text. A PDF opens again at the page
it was left at (the newest 300 files are remembered); Markdown and text
open at the top.

- **PDF**, drawn by [poppler](https://poppler.freedesktop.org/): pages one
  under another, fitted to the width or zoomed (Ctrl + wheel); a sidebar
  with the outline, when the document has one, and the pages; search with
  every match marked (Ctrl+F, Enter / Shift+Enter); text selected by
  dragging and copied with Ctrl+C; links followed, inside the document or
  out; night mode, which turns the pages' colours over and keeps their hues
  (Ctrl+I); printing (Ctrl+P); and a password asked for when the file has
  one. Only the pages on screen are rendered, so long documents open at
  once.
- **Markdown**, laid out: headings, emphasis, lists and task lists, quotes,
  code, tables, local images, links (to other documents, which open in the
  reader, and to headings in the page) and footnotes; Ctrl+U shows the
  source.
- **Plain text** in a monospaced font, UTF-8 or Latin-1.

The text keeps to a comfortable width, centred; Ctrl + / − / 0 changes its
size.

## Orbit-Play

A player for video and audio, on [GStreamer](https://gstreamer.freedesktop.org/)
with FFmpeg's decoders behind it (`gstreamer1.0-libav`), so practically
every format plays — MKV, MP4, WebM, AVI, FLV, WMV, RMVB, MP3, FLAC, Opus…
— decoded on the GPU where it can (VA-API). The picture is drawn into the
window by GTK; audio shows the album's cover, title and artist.

The folder is a playlist: previous and next, and on to the next when one
ends. Audio tracks and subtitles — embedded, the file of the same name
beside the video (`filme.srt`, `filme.pt-BR.srt`), or one chosen — speed
from 0.25× to 2×, frame by frame. The controls go a moment after the
pointer stops while a video plays. A file of five minutes or more goes on
from where it was left, unless that was in its first or last half minute.

It is an MPRIS player (`org.mpris.MediaPlayer2.orbitplay`), so the panel's
media buttons, the media keys and `playerctl` see and control it: play and
pause, previous and next in the folder, seeking, the volume, and the title,
artist and length.

Old **Flash movies** (`.swf`) are not video: they are handed to
[Ruffle](https://ruffle.rs/), the Flash Player emulator, in a window of its
own (`ruffle` in `~/.local/bin` or on the PATH).

| Key | | Key | |
| --- | --- | --- | --- |
| Space | play, pause | ← → | 5 s back, on (Shift: 60 s) |
| ↑ ↓ | volume | M | mute |
| , . | frame back, on | [ ] Backspace | slower, faster, normal |
| PgUp PgDn | previous, next | F or F11 | full screen |

## Orbit-Edit

A text and code editor on [GtkSourceView](https://gitlab.gnome.org/GNOME/gtksourceview):
highlighting for hundreds of languages, line numbers, auto-indentation,
search and replace with regular expressions, the minimap. Of its own:

- **Several cursors.** Ctrl+D selects the word, then adds the next
  occurrence; Ctrl+click adds a cursor; Alt+drag selects a column, a cursor
  per line. What is typed at one goes in at all — dead keys and input
  methods too — and so do Backspace, Delete, Enter, the arrows, copy and
  paste (a line per cursor when the counts match). Escape: back to one.
- **Indentation.** Guides at every level, through blank lines; blocks fold
  by indentation from the arrow in the margin or Ctrl+Shift+[ / ]. A
  file's own indentation — tabs, or how many spaces — is read from it.
- **The folder** in a sidebar (Ctrl+B), and Ctrl+P to open a file of it by
  a few letters of its path.
- **The session.** Closing never asks: the tabs, their cursors and any
  unsaved text come back next time (`~/.local/state/orbit/edit/`).
- Ctrl+/ comments lines in or out; Ctrl+G goes to a line; the status line
  shows and changes the indentation and the language; UTF-8 or Latin-1
  and LF or CRLF are kept as found. Options in `~/.config/orbit/edit.yaml`.

## Orbit-Files

A file manager with [Yazi](https://yazi-rs.github.io/)'s speed in a window,
and the best of Thunar, Caja, Nautilus, Konqueror and Nemo.

- **Fast.** A folder is read on a thread — one `readdir` and one `lstat`
  per entry, the type guessed from the name — and fills in as it is read:
  fifty thousand files list and sort in about 0.2 s, the window never
  waits. A monitor keeps it current entry by entry.
- **Three views of one folder**, switched with Ctrl+1/2/3: a list with
  sortable columns; icons with thumbnails (the shared thumbnail cache, or
  the system's thumbnailers: images, videos, PDFs); and Yazi's columns —
  the parent folder, the folder, and a preview of the selection (images,
  text highlighted, a PDF's first page, video and audio to play, a
  folder's contents).
- **Tabs and two panes** (F10); F5 / F6 copy or move to the other pane or,
  with one pane, to a folder chosen in a dialog.
- **Selection** with a box on every entry, Ctrl+click or Ctrl+Space for one
  more (or one less), Shift+click or Shift+arrows for a run, Ctrl+A all,
  Ctrl+I the rest instead.
- **The function keys** as in Total Commander: F1 the keys, F2 rename, F3
  find, F4 edit (text in Orbit-Edit), F5 copy, F6 move, F7 new folder, F8 to
  the trash, F9 view (in Orbit-View, Orbit-Read or Orbit-Play), F10 two
  panes, F11 full screen, F12 a terminal here.
- **Places**: the computer and home, the user's folders, the trash, the
  bookmarks (GTK's, shared with every file dialog: + on their heading for
  the folder open, Ctrl+D or "Add to bookmarks" for the selected ones, or
  folders dropped there; dragged to reorder; a right click moves one up,
  down or removes it), disks
  (mount, eject) and *Connect to server* — SMB, SFTP, FTP, WebDAV through
  GVfs, with the password asked for. Under "Devices", volumes only:
  folders a server mounts into home (NFS, bind mounts) are left out unless
  `devices: all` is set in `~/.config/orbit/files.yaml`. Every place has
  a menu on its right click: open, open in a new tab, add to bookmarks,
  properties; the trash's empties it (asked first), a device's ejects it.
  Below the places, the selection's thumbnail, name and size.
- **The mouse's back and forward buttons** go through the history.
- **Copy, move, trash, delete** on threads, with progress and a stop
  button; a file already there asks: skip, keep both, replace (or all).
  Cut, copy and paste go to and from Nautilus, Thunar, Nemo and PCManFM;
  drag and drop moves within a disk and copies across (Ctrl copies, Shift
  moves).
- **Rename** in place (F2), or many at once as Thunar does: find and
  replace with regular expressions, numbering from a pattern, text before
  or after, case — every new name shown before anything changes.
- **Actions** of your own in the context menu, as Thunar's and Nemo's
  ([`examples/orbit/files-actions.yaml`](examples/orbit/files-actions.yaml)),
  and **archives**: compress to zip, tar.gz, tar.xz, tar.zst or 7z; extract
  here.

| Key | | Key | |
| --- | --- | --- | --- |
| j k, ↓ ↑ | down, up | h l, ⌫ ⏎ | up a folder, open |
| gg G | first, last | Space | mark and go on |
| yy dd pp | copy, cut, paste | / or Ctrl+F | find (filter) |
| Ctrl+C X V | copy, cut, paste | F2 | rename (many: bulk) |
| Delete | to the trash | Shift+Delete | delete for good |
| Alt+← → ↑ | back, forward, up | Ctrl+L | type a path or `smb://…` |
| Ctrl+H | hidden files | Ctrl+T, Ctrl+W | new tab, close tab |
| Ctrl+click, Ctrl+Space | one more or less | Shift+click, Shift+↑ ↓ | a run |
| Ctrl+A | select all | Ctrl+I | invert the selection |
| F1 | the keys | F3 | find in the folder |
| F4 | edit | F5, F6 | copy, move (other pane or a folder) |
| F7 | new folder | F8, Shift+F8 | to the trash, delete for good |
| F9 | view | F10 | two panes |
| F11 | full screen | F12 | a terminal here |
| Ctrl+R | read the folder again | Ctrl+D | bookmark the folder |

## Orbit-Term

A terminal whose prompt is part of the window: it stays at the top, and
outputs never mix with it. Each command's output fills the box below,
never wrapped — scrolled both ways — in its colours; the last 50 that
worked (exit code 0 and nothing on stderr) are listed on the right, a
click showing one again (`~/.local/state/orbit/term/`).

Commands run in one shell session that loads `~/.shell/*.sh` (or
`~/.bash_aliases`): `cd`, `export` and aliases hold from one command to the
next. Interactive programs — editors, `htop`, `less`, `ssh`, `sudo`… (the
built-in list plus `interactive:` in `term.yaml`), or any command run with
Ctrl+Enter — run in a real terminal (VTE) that takes the output's place and
the keyboard until they end. ↑ ↓ walk the commands run before, Ctrl+C
interrupts (twice: kills), Ctrl+L clears the output; `font:` in `term.yaml`
sets the font.

## Orbit-Pathfinder

A web browser without telemetry, on WebKitGTK 6.0, built around a sidebar
of services — mail, chat, work — in groups, as Wavebox lays them out. Each
service keeps its storage to itself (or shares it with the others naming
the same `profile`, for one Google login), shows its unread count
([Ferdium](https://github.com/ferdium/ferdium-recipes)'s recipes) and its
notifications, and is unloaded after `hibernate_after` minutes unused
unless `always_active`. Ads and trackers are blocked by EasyList and
EasyPrivacy (downloaded, any Adblock list in `blocklists:`), and tracking
parameters are stripped from links. The services are in
`~/.config/orbit/pathfinder.yaml`, which the sidebar's "+" and "Edit…"
write too (see [`examples/orbit/pathfinder.yaml`](examples/orbit/pathfinder.yaml)).

## Orbit-Safe

The keyring's passwords and one-time codes, opened only after
authenticating — Orbit's place of Seahorse. The keyring is reached over the
Secret Service API (gnome-keyring today), so the safe shows what the
applications keep there: search, copy (marked as a secret, wiped after
30 s), edit, new, delete, and a password generator. One-time codes (TOTP,
as Google Authenticator makes them) come from a base32 key or an
`otpauth://` link and are kept in the keyring too. Opening asks what
`/etc/pam.d/orbit-safe` asks — the password by default; a fingerprint, the
face or a code from the phone when their PAM modules are added there — and
it closes after 5 minutes unused, with the session's lock and with Esc.
Options in `~/.config/orbit/safe.yaml`.

## Orbit-Aigent

Talk to a coding agent by voice. The daemon, started with the session,
keeps the microphone open and waits for a wake word ("Orbit" or "Jarvis",
`wake:` in `aigent.yaml`), hears
the request until a pause (Whisper, through whisper.cpp, on the GPU with
the `vulkan` feature), hands it to the agent and speaks the answer (Piper),
in Portuguese or English as it was asked. Mod+A starts listening or
cancels.

- **Agents:** Claude Code today (`claude -p`, the session resumed between
  requests); Codex CLI, Gemini CLI, OpenCode and Kimi Code to come.
  `orbit-aigent agent <name>` switches.
- **Confirmation:** anything that changes something is asked aloud ("Posso
  abrir o kitty?") through the agent's permission prompt (`orbit-aigent
  approve`, an MCP tool) and answered by a spoken yes or no, or a click.
- **A local voice** (`voice:` in `aigent.yaml`): Gemma 3 4B in llama.cpp's
  `llama-server` sorts each request first — a task goes to the agent,
  announced at once; conversation is answered by the voice itself, sentence
  by sentence as it is written.
- **The desktop's context:** with each request the agent is told the
  focused window and, under a terminal, the working directory of what runs
  there; the selected text only when the request speaks of it ("o texto
  selecionado", "this selection"), so a password selected in a terminal
  does not go along unasked. `context: false` leaves it out.
- **Answer profiles:** *programming* (terse, technical, exact names) or
  *conversation* (explained, saying what it will do before changing
  anything); `auto`, the default, picks by the focused window, a terminal
  or an editor being programming. `profile:` in `aigent.yaml`,
  `orbit-aigent profile NAME`, or the sphere's menu.
- **Interrupting:** "Jarvis, para" silences it; anything else after the
  name is a new request. Its own voice through the speakers is taken out by
  PipeWire's echo canceller (`data/pipewire/`). It is deaf while the
  session is locked, and turned off and on from the sphere's menu or
  `orbit-aigent off|on`.
- **The panel's `aigent` module** shows it as a sphere: white waiting, red
  listening, yellow speaking, its edge moving with the sound.

## Orbit-MCP

The desktop for an AI agent: an MCP server that lets Claude Code, or any
agent that speaks MCP, use Orbit as the Chrome extension lets it use a
browser. Add it once:

```sh
claude mcp add --scope user orbit -- orbit-mcp
claude mcp add orbit -- ssh HOST orbit-mcp      # another machine's desktop
```

From a console or over SSH, with no session in its environment, it finds
the user's running orbit-core, its Wayland display and its session bus by
itself. Its tools:

| Tool | What it does |
| --- | --- |
| `desktop` | The monitors, the workspaces and every window (id, application, title, place, focus) |
| `screenshot`, `zoom` | A monitor or one window, scaled to what the model reads whole; a part at full detail. Its pixels are the coordinates of the next actions |
| `click`, `move`, `drag`, `scroll` | The pointer, at a point of the last screenshot (a virtual pointer on each monitor) |
| `type`, `key` | Text as the keyboard types it, with the keys of the active layout (what the layout has no key for goes through the clipboard, which is then put back); combinations such as `ctrl+l`, `super+2` |
| `read_window`, `act` | What a window holds, from its accessibility tree (AT-SPI): each element with a reference, role, name, value and state; `click`, `focus` or `set_text` on a reference |
| `command` | orbit-core's commands: focus, move, close, fullscreen, workspaces |
| `open` | An application by name (`calculadora`, `files`, `firefox`), with a file or an address; or a file or an address alone |
| `clipboard`, `wait` | Read or set the clipboard; wait for something to finish |

The user stays in charge, by orbit-core and not by the agent's good will
(`crates/orbit-core/src/agent.rs`):

- **An orange frame** runs round every monitor while the agent acts, and
  for four seconds after. Screenshots leave it out.
- **Mod+Shift+Escape** stops the agent at once: orbit-core drops its
  pointer and keys from then on (also halfway through a `type`), and every
  tool answers that the user stopped it, so it asks. The same keys let it
  act again. `orbitctl agent stop|allow`, too.
- **Nothing while locked**, and **no keys at a password prompt**: orbit-core
  holds back the agent's keys while the keyboard is on the greet, a polkit
  or keyring prompt, pinentry, ssh-askpass or Orbit-Safe; orbit-mcp also
  refuses to read such a window or write into a password field through the
  accessibility tree.
- Releases always go through, so a key or a button is never left down.

What an agent may do is chosen in Orbit-Settings, **AI agents**: seeing
the screen, the pointer and the keyboard, opening applications and
arranging the windows, the clipboard, or nothing at all
(`~/.config/orbit/mcp.yaml`, read at every action). The same page
connects Claude Code and Codex. These choices bind an agent that comes
through Orbit-MCP; a program that runs as the user can still do what the
user can.

The tree's positions are the application's: GTK leaves its margins out,
so they can be some pixels off; acting on a reference needs no position.
Chromium and Electron answer on the accessibility bus only with
`--force-renderer-accessibility`.

## Building and running

**From packages.** Orbit is packaged as `.deb` (`distro/build-debs.sh`) and
served from its public apt repository, **https://rationalazimuth.com/orbit**,
for Debian 13 (trixie) on amd64. Add its key and source, and a Debian 13
system becomes Orbit:

```sh
curl -fsSL https://rationalazimuth.com/orbit/orbit-archive-keyring.gpg \
  | sudo tee /usr/share/keyrings/orbit-archive-keyring.gpg >/dev/null
echo "deb [signed-by=/usr/share/keyrings/orbit-archive-keyring.gpg] https://rationalazimuth.com/orbit trixie main" \
  | sudo tee /etc/apt/sources.list.d/orbit.list
sudo apt update
sudo apt install orbit-desktop     # the whole session: core, login, panel, dock and every application
```

Or only some programs, e.g. `sudo apt install orbit-panel orbit-dock` on
another compositor, or `orbit-files`, `orbit-term`, `orbit-view`… one by
one. Every Orbit package has the same version (`0.1.0+git<date>.<commit>`),
so `sudo apt upgrade` keeps them in step. The rest comes from Debian's own
repositories. The public repository carries only Orbit's packages: the
metapackages that need third-party ones (`orbit-apps`, `orbit-media`,
`orbit-studio`, `orbit-dev`) are only in the full repository of
[Orbit Linux](#orbit-linux). The key ("Orbit Linux Archive", `33CD 1DA3 80C2
3E38 A916 3BE0 F1FB B3C7 B040 716C`) replaced the pre-release one on
2026-11-12: a system set up before then needs the new key file above.

**From source.** Requirements: Rust 1.92+, GTK 4.12+ and
`gtk4-layer-shell`, with the development files of what each program uses:
glycin's loaders, bubblewrap and libseccomp (Orbit-View's sandbox), poppler
(Orbit-Read), GStreamer (Orbit-Play, Orbit-Blink's recording and the
remote edition), GtkSourceView 5 and libspelling (Orbit-Edit), VTE for GTK 4
(Orbit-Term), WebKitGTK 6.0 (Orbit-Pathfinder), PAM (orbit-greet,
Orbit-Safe), and for orbit-core libseat, libinput, libudev, GBM, libdrm,
xkbcommon, libdisplay-info and pixman; clang and cmake build whisper.cpp
for Orbit-Aigent. Orbit-Files uses GVfs for network shares and zip, unzip,
tar and 7z for archives. On Debian 13 (the list the package builds use,
[`distro/ci/build.sh`](distro/ci/build.sh)):

```sh
sudo apt install build-essential pkg-config clang cmake \
  libgtk-4-dev libgtk4-layer-shell-dev libseccomp-dev libpoppler-glib-dev \
  libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev libgstreamer-plugins-bad1.0-dev \
  libgtksourceview-5-dev libspelling-1-dev libvte-2.91-gtk4-dev libwebkitgtk-6.0-dev \
  libseat-dev libinput-dev libudev-dev libgbm-dev libxkbcommon-dev libdrm-dev libsystemd-dev \
  libdisplay-info-dev libpixman-1-dev libssl-dev libsqlite3-dev libpam0g-dev \
  libfontconfig-dev libfreetype-dev libasound2-dev libpipewire-0.3-dev libdbus-1-dev \
  libxcb1-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libegl-dev libgles-dev \
  glycin-loaders bubblewrap gstreamer1.0-libav gvfs-backends p7zip-full unzip zip
cargo build --release                  # every program; or -p orbit-panel -p orbit-dock…
./target/release/orbit-panel &
./target/release/orbit-dock &
```

Start the panel first. Each surface reserves its edge (layer-shell exclusive
zone) and the compositor lays them out in the order they appear: a left
panel started first keeps the full height, and a top dock started after it
takes the top edge to the right of the panel.

To install into `~/.local/bin` and start both in the right order from the
compositor's configuration:

```sh
scripts/install.sh                 # builds and installs every program and orbit-session into ~/.local/bin
orbit-session                      # (re)starts the panel, then the dock
orbit-session --fallback 'eww …'   # runs another panel if Orbit cannot start
```

`orbit-session` runs the panel and the dock under `orbit-supervise`, which
starts them again when they crash and gives up, with a critical
notification, after five crashes in five minutes; it also starts
Orbit-Notify when no notification server runs, Orbit-Aigent when installed,
and orbit-remote-server when `remote.yaml` says `start: true`.

In sway, e.g. `exec ~/.local/bin/orbit-session` — and set `gaps top`/`gaps
left` to 0 if they were reserving room for another panel: Orbit reserves its
own.

Runtime: orbit-core, or another Wayland compositor with `wlr-layer-shell`
(Orbit was first developed on sway; the `windows`, `workspaces` and
`monitors` modules talk to a sway-compatible IPC, which orbit-core provides). Optional: `grim` for
the blurred confirmation screen, `ddcutil` for external-monitor brightness.
The panel and dock also have an X11 backend (EWMH dock hints and struts),
tested on bspwm in earlier versions.

## Orbit Linux

A distribution built around Orbit: **Debian 13 plus the Orbit repository**,
never a fork of Debian — kernel, drivers, security and firmware stay
Debian's. The plan (in Portuguese) is in
[`docs/PLANO-DISTRO.md`](docs/PLANO-DISTRO.md).

- **Packages.** Every Orbit program is a `.deb`, and metapackages gather
  them: `orbit-desktop` (core, panel, dock, the applications, sound,
  network, portals), `orbit-studio` (the [ArtCraft](https://github.com/storytold)
  suite — GridCraft, WordCraft, DeckCraft, VectorCraft, PhotoCraft,
  EffectCraft, LightCraft, SoundCraft, FigCraft, FilmCraft, DesignCraft,
  CADCraft, PdfCraft — beside the classics it may one day replace),
  `orbit-apps`, `orbit-media` and `orbit-dev`.
- **Repository.** Built with aptly from the lists in
  [`distro/repo/`](distro/repo): the part of Debian 13 Orbit uses, with
  every dependency and the security updates (and the 32-bit libraries Steam
  needs); Orbit's own packages; ArtCraft's and other projects' official
  `.deb` releases (VSCodium, Yazi, Headlamp…); vendors' own repositories
  (Docker, Chrome, Steam, Tailscale…); the newest VS Code and Firefox.
  Signed, synced every night, and self-sufficient: a system debootstraps and
  installs every metapackage from it alone. The debs and the ISO are built
  at home in Debian 13 containers; GitHub keeps only the code. aptly runs on
  the web server itself, and only its Orbit part (`orbit-public`: Orbit's
  packages without the metapackages in
  [`public.exclude`](distro/repo/public.exclude)) is served, at
  https://rationalazimuth.com/orbit (how to use it: [Building and
  running](#building-and-running)). `distro/build-debs.sh --arm64`
  cross-compiles the station for the Raspberry Pi.
- **The live ISO** ([`distro/iso/`](distro/iso), live-build): Debian 13
  with orbit-desktop, running Orbit in the Live, with Orbit's boot menu and
  Plymouth theme (the moon travelling the outer orbit). **Install Orbit
  Linux** runs debian-installer offline, copying the Live: it asks the
  user, password, hostname and disk, and the rest is Orbit's — btrfs with
  subvolumes and snapper on `/`, systemd-boot with one unified kernel image
  per kernel (GRUB on BIOS machines), zram, a separate `/home` above
  120 GB, optionally encrypted (LUKS2, opened by the user's password at
  login, with a recovery key). The keyboard is asked (Brazilian offered
  from the language) and kept as the first layout after the install. The
  current ISO, **Orbit Linux 1.2.1**, is at
  https://rationalazimuth.com/orbit/ with its checksum.
- **An existing `/home` is never erased:** one found before partitioning (a
  filesystem, an LVM or LUKS volume, or a btrfs home subvolume) is kept as
  it is, the system going to another disk or beside it; the new user takes
  back the folder of the same name with its owner's ids. Disks under 40 GB
  are refused.
- **orbit-install**, Orbit's own installer in Rust and GTK, started from
  inside the Live (no boot entry of its own): one screen that detects the
  disks, the network and the GPU and proposes the install (a desktop, or a
  server with its services), a single partition holding `/` and `/home`
  cleared of all but `/home`, and "wipe everything" always offered. Its
  root half, `orbit-install-backend`, is done (UEFI: the disk partitioned,
  the Live copied, the user made), sharing the install steps
  ([`distro/install/steps.sh`](distro/install/steps.sh)) with
  debian-installer; the screen, BIOS and a kept `/home` are next.
- **Security and services.** Every install drops incoming connections
  (`orbit-firewall`: nftables, its own `inet orbit` table, a file per
  service). Orbit-Settings' Services page and `orbitctl services` switch
  services on and off and remove them, through a root helper under polkit
  that undoes a failed list; today they hold the firewall and
  orbit-remote-server, and the network, storage and media services come
  next, each a package of its own (`docs/PLANO-DISTRO.md` §12).
- **Status.** Packages, repository, the greet, the firewall, the Services
  page and the ISO done (0.6a: a clean UEFI install boots into the locked
  greet); orbit-install's screen next.

## orbit-remote-server and orbit-local-station

A later, remote edition of Orbit Linux, in the spirit of LTSP, made of a pair
that works only together:

- **orbit-remote-server:** a sharing layer of orbit-core, not a second
  Orbit: a separate process the core hands its frames to (straight from the
  GPU) and takes the remote keyboard, mouse and gamepads from. The session
  is the real one, every application included, so an Orbit machine can sit
  at home or in the cloud and be used from anywhere. First it mirrors the
  screens; then the client gets a screen of its own resolution in the same
  session, the local screens locked meanwhile (`serve --virtual` makes that
  screen today; the locking is to come).
- **orbit-local-station:** no local interface of its own; it pulls the
  greeter, and then the whole session, straight from the server; the greet
  of a full Orbit machine chooses between its local desktop and a remote
  one.
- **Now:** pairing by a code shown on the server (only while its session is
  unlocked), a token kept after; the video (VA-API or NVENC, H.264) and the
  sound (Opus) over WebRTC; the client's keys and mouse back, the core
  keeping Ctrl+Alt+Backspace and the console switches from them.
- **Clients:** in Rust and [Slint](https://slint.dev) — a web page in any
  browser, the station (drawn straight on the screen, no compositor) and,
  much later, Android and iOS. The desktop applications stay GTK4.
- **Media:** GStreamer with the GPU's encoders (VA-API or NVENC), or x264 in
  software where the GPU does not encode, over WebRTC, decoded on the
  client's GPU; the sound goes to the client today, the microphone and
  webcam going up to the server as PipeWire devices are to come. The target
  is the latency of Sunshine + Moonlight: 20 ms or less on the local network
  (not measured yet).
- **Several people on one server** (planned,
  [`docs/PLANO-MULTISESSION.md`](docs/PLANO-MULTISESSION.md)): today one
  client at a time uses the server's own session; next, a room of
  stations, each person logging in from the station to a session of their
  own (a headless orbit-core each, a broker in front). The headless core
  (`orbit-core --headless`) runs; the rest is to come.
- **Storage:** a USB drive or external disk plugged into the device in hand
  (TV, phone, stick) is seen and used by Orbit; the user's whole environment
  could even live on that disk and travel with them.
- **Why:** it would replace the Sunshine/Moonlight streaming used today to
  reach a remote machine.
- **Network boot:** stations need nothing installed. LTSP
  ([`distro/ltsp/`](distro/ltsp)) serves a small image that boots straight
  into orbit-local-station — a Debian 13 one for PCs, a Raspberry Pi OS one
  for the Pi 4 (its V4L2 H.264 decoder) — from an iPXE menu, dnsmasq as a
  proxy DHCP leaving the network's own DHCP alone. `decoder:` in
  `station.yaml` picks VA-API, V4L2 or software (`auto` tries them in that
  order).
- **The link's numbers:** Ctrl+Alt+I on the station shows, in a corner over
  the session, the round trip to the server, jitter and packets lost, the
  bitrate, the frames shown each second, the server's encoder with its
  median and worst time a frame, and the decoder here (`stats: true` in
  `station.yaml` shows it from the start).
- **Input:** keys and the mouse over WebRTC data channels (ordered for
  keys and buttons, unordered for motion); gamepads and joysticks
  recreated on the server as uinput devices with the same USB ids (SDL and
  Steam know them).
- **Started with the session** when `~/.config/orbit/remote.yaml` (else
  `/etc/orbit/remote.yaml`) says `start: true`; `virtual: true` for
  `serve --virtual`.
- **Testing:** a PC and a Raspberry Pi 4 booted from the network and
  showed a VM's session (October 2026; that VM is gone, a new station
  server comes first). A headless core beside a running session, encoding
  1920×1080 with x264, took 22 ms a frame (median, 27 ms at the 95th
  percentile). Next: latency under 20 ms measured glass to glass, the
  microphone, and several monitors.

## Configuration

Everything lives in `~/.config/orbit/` (or the directory given with
`--config DIR`), one file per part:

```text
~/.config/orbit/
├── core.yaml         the compositor: monitors, wallpaper, layouts, devices, window rules, startup
├── keys.yaml         the compositor's shortcuts: a combination to an IPC command
├── panel.yaml        edge, size, monitor, maintenance, and the module lists
├── dock.yaml         the dock and its launchers
├── style.css         user stylesheet, on top of the built-in theme
├── modules/
│   ├── clock.yaml    one optional file per panel module
│   ├── weather.yaml
│   └── …
├── greet.yaml        the login card's power commands
├── notify.yaml       bubbles, the centre, the history
├── files.yaml        Orbit-Files (files-actions.yaml: its own actions)
├── edit.yaml         Orbit-Edit
├── term.yaml         Orbit-Term: the font, interactive programs
├── view.yaml         Orbit-View
├── clip.yaml         Orbit-Clip
├── pathfinder.yaml   Orbit-Pathfinder's services and block lists
├── safe.yaml         Orbit-Safe
├── aigent.yaml       Orbit-Aigent: wake words, agents, the local voice, context, profile
├── remote.yaml       orbit-remote-server started with the session
└── station.yaml      orbit-local-station: the server, the monitor, the decoder, the link's numbers
```

System-wide files are in `/etc/orbit/`: `login.yaml` (Orbit-Login: the
default user, the encrypted `/home`), and `remote.yaml` and `station.yaml`
for every user.

Every file and every key is optional. A module is turned on by listing it in
`panel.yaml` under `start`, `center` or `end`, in display order. A module that
is unknown or whose file has an error is left out with a message in the log;
the rest of the panel still starts. [`examples/orbit/`](examples/orbit) has
every key, and [`examples/maintenance/`](examples/maintenance) runs the panel
and dock on a second monitor with the layout grid shown:

```sh
./target/release/orbit-panel --config examples/maintenance &
./target/release/orbit-dock --config examples/maintenance &
```

The weather pictures (from the brweather themes) are not distributed here;
point `icon_dir` in `modules/weather.yaml` at them, or Nerd Font glyphs are
used instead.

## Colours and languages

**Colours.** The panel and the dock use a dark or a light palette
([`data/palette-dark.css`](data/palette-dark.css),
[`data/palette-light.css`](data/palette-light.css)) following the system's
`color-scheme`, and the system's `accent-color` when it has one — both read
from the XDG desktop portal, and changed live. With no preference, the GTK
theme decides (`GTK_THEME`, else the configured theme; "…-dark" means dark).
Every colour is a named `@orbit_*` colour that `style.css` can redefine.

**Languages.** Text is translated with [Fluent](https://projectfluent.org/):
one file per language in [`data/i18n/`](data/i18n), English
([`en-US.ftl`](data/i18n/en-US.ftl)) being the source and the fallback. The
language comes from `LC_ALL`, `LC_MESSAGES` or `LANG`. To translate Orbit,
copy `en-US.ftl` to your locale (e.g. `de-DE.ftl`), translate the text after
each `=`, and add the file to `CATALOGS` in
[`crates/orbit-app/src/i18n.rs`](crates/orbit-app/src/i18n.rs); a test checks
that every catalog has every message. Dates, weekdays and months already
follow the locale.

## Project layout

| Crate | Purpose |
| --- | --- |
| `orbit-common` | Configuration, CSS loading, display-backend abstraction |
| `orbit-backend-wayland` | Wayland backend: layer-shell |
| `orbit-backend-x11` | X11 backend: EWMH dock type, struts and positioning |
| `orbit-app` | Startup shared by the panel, the dock and the applications; icons, theme, translations |
| `orbit-panel` | The panel and its modules |
| `orbit-dock` | The dock |
| `orbit-calc` | The calculator |
| `orbit-clip` | The clipboard history |
| `orbit-blink` | The screen capture and recording |
| `orbit-monitor` | The system monitor |
| `orbit-view` | The image viewer |
| `orbit-read` | The document reader |
| `orbit-play` | The media player |
| `orbit-edit` | The text editor |
| `orbit-files` | The file manager |
| `orbit-pathfinder` | The web browser |
| `orbit-term` | The terminal |
| `orbit-notify` | The notification server |
| `orbit-run` | The command line (Mod+R) |
| `orbit-core` | The compositor |
| `orbit-greet` | The login and lock screen |
| `orbit-login` | The sessions on the seat, and the switch between users |
| `orbit-polkit` | The polkit authentication agent |
| `orbit-prompter` | The keyring's password prompts |
| `orbit-protocols` | Orbit's private Wayland protocols (`orbit_greet_v1`) |
| `orbit-ipc` | The i3/sway IPC protocol: served by orbit-core, spoken by the panel, the applications and orbitctl |
| `orbitctl` | Commands to the compositor; `health` and `services` |
| `orbit-settings` | Every setting of the desktop, and the desktop menu |
| `orbit-services` | The services' catalogue, its root helpers (`orbit-services-helper`, `orbit-accounts-helper`) |
| `orbit-wallpaper` | The video wallpaper |
| `orbit-safe` | The passwords and one-time codes |
| `orbit-aigent` | The voice layer for coding agents |
| `orbit-mcp` | The desktop for an AI agent, over MCP |
| `orbit-audio` | Sound as bars, shared by the panel's spectrum and Orbit-Aigent |
| `orbit-markdown` | Markdown laid out in a GTK text view, for Orbit-Read |
| `orbit-remote-server` | The session shared over the network |
| `orbit-local-station` | The station that shows it |
| `distro/` | Packaging: `build-debs.sh`, the metapackages, the apt repository's lists and sync, the live ISO (`iso/`), the install steps and `orbit-install-backend` (`install/`), the firewall (`firewall/`), the network-booted stations (`ltsp/`), the release and boot look (`release/`) |

The plans (in Portuguese) are in [`docs/`](docs): the panel
([`PLANO-PAINEL.md`](docs/PLANO-PAINEL.md)), the compositor
([`PLANO-CORE.md`](docs/PLANO-CORE.md)), notifications
([`PLANO-NOTIFY.md`](docs/PLANO-NOTIFY.md)), the browser
([`PLANO-PATHFINDER.md`](docs/PLANO-PATHFINDER.md)), the distribution
([`PLANO-DISTRO.md`](docs/PLANO-DISTRO.md)), the settings
([`PLANO-SETTINGS.md`](docs/PLANO-SETTINGS.md)) and several sessions on one
server ([`PLANO-MULTISESSION.md`](docs/PLANO-MULTISESSION.md), in English). What is done and what is
pending, component by component, is in [`docs/pending.md`](docs/pending.md),
and the day by day in [`docs/WORKLOG.md`](docs/WORKLOG.md).

## Contributing

Ideas and feedback are welcome. The project is young: please open an issue to
discuss larger changes before a pull request.

## License

Orbit Rack is licensed under the
[GNU General Public License, version 3 or any later version](LICENSE).

`data/pathfinder/recipes` holds the recipes of
[ferdium-recipes](https://github.com/ferdium/ferdium-recipes), under the MIT
license ([its text](data/pathfinder/recipes/LICENSE.md)). The block lists
(EasyList, EasyPrivacy) are not shipped: Orbit-Pathfinder downloads them.
