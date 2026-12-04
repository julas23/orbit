# Several sessions on one server (remote edition)

Plan, 2026-12-03. Today `orbit-remote-server` serves **one client at a
time** (`serve.rs`: a second one is answered `busy`), sharing the one
session of the machine it runs on: an Orbit machine used from elsewhere.
A room of stations — a lab, a classroom, an office of thin clients — needs
the other shape: **N stations, N people, N sessions on one server**, each
person with their own desktop, sound and input, none seeing the others'.
This plan is that, built from what exists (§9 of `docs/pending.md` keeps
the one-session work: latency, the microphone, several monitors).

## 1. What exists to build on

- **Virtual monitors** in orbit-core (`virtual_output.rs`): outputs with no
  screen behind them, a timer at the mode's rate standing in for the
  vblank, read only through screen copies. `serve --virtual` already makes
  one at the client's size.
- **The GPU through its render node** (`udev.rs` picks it in sysfs; the
  remote server captures into GBM dmabufs on it and encodes there:
  VA-API or NVENC).
- **orbit-login** opens a user's session through PAM and logind
  (`worker.rs`: `orbit-login --session USER VT COMMAND`), and the greet's
  *Remote* choice already checks a password for a station (`station`
  request).
- **Pairing and tokens** (the server keeps only their SHA-256), the
  WebRTC transport, input on data channels, gamepads as uinput devices,
  the station booted over the network (LTSP, `distro/ltsp/`).

## 2. The shape

```
 station ──wss/7311──▶ orbit-remote-broker (root, one per server)
    │                     │  greeter session for a new station
    │                     │  PAM: who logs in
    │                     ▼
    │               orbit-login --remote USER  ──▶ logind session (no seat)
    │                     │                         orbit-core --headless
    │                     │                         orbit-session (panel, dock…)
    │                     │                         orbit-remote-server --session
    └──────WebRTC (UDP)───┴─────────────────────────▶ (one per session)
```

- **One orbit-core per session, headless.** A new backend beside `udev`
  (DRM) and `winit` (nested): no DRM, no libinput, no libseat; the render
  node only, opened as the user (the `render` group), and virtual outputs
  only. The input is the remote server's virtual pointer and keyboard,
  as today. One process per person keeps them apart the way they are
  apart on separate machines: one compositor serving several people
  (several seats in one core) was considered and left out — every client
  of one person would share a process with every other person's.
- **Sessions without a seat.** logind sessions of class `user` with no
  seat and no VT, as an SSH login is: `pam_systemd` gives each its user
  manager, its D-Bus, its PipeWire, its `XDG_RUNTIME_DIR`. Nothing in the
  session may assume `seat0` (today `worker.rs` sets `XDG_SEAT=seat0` and
  a VT: the remote path takes neither).
- **A broker in front.** `orbit-remote-broker`, a small root service, is
  the only thing listening on TCP 7311. A station (or the web page)
  connects to it; it shows a **greeter session** (a headless core running
  orbit-greet as the greeter user, streamed like any other), checks the
  password through PAM, starts the person's session through orbit-login,
  then hands the station over to that session's remote server. It proxies
  only the signalling (the WebSocket); the media goes straight between the
  station and the session's server.
- **The remote server, once per session**, listening on a Unix socket the
  broker reaches, not on the network; `--session` mode: a virtual output
  made at the client's size, as `--virtual` does now.
- **Ports.** ICE's UDP range (`ICE_PORTS`, 7320–7339 today) becomes a
  slice per session out of a larger range the firewall opens
  (`10-remote.nft`), or one UDP port multiplexed for every session (ICE
  candidates on a shared socket); to measure which webrtcbin allows.

## 3. Lifecycle

- **Login:** a station with no session shows the greeter; the password
  starts the session (or finds the person's, if they already have one on
  this server: one session per person, the station taking it over).
- **Disconnect:** the session stays (a cable pulled, a station rebooted),
  locked, for a time set on the server (`keep: 30m`); the person comes
  back to it from any station. **Logout** ends it at once.
- **Power:** a station's power menu turns off the station, never the
  server (the issue found on 2026-10-24, §9): in a remote session the
  session menu offers "log out" and "turn this station off".
- **Limits:** a maximum of sessions on the server; memory and CPU per
  person through systemd's user slices (`MemoryMax`, `CPUWeight`), so one
  person's browser cannot starve the room.
- **The server's view:** `orbitctl sessions` (who, from which station,
  since when, CPU, memory, the encoder), ending one; the same on a page
  of Orbit-Settings.

## 4. Isolation

- **Input devices.** A gamepad recreated through uinput is a system
  device: today `71-orbit-remote-uinput.rules` gives `/dev/uinput` to the
  seat's user (`uaccess`), which seatless sessions do not have. Each
  session's devices must be readable by that session's user only (an ACL
  set by the broker on the new event node, or the devices made by the
  broker for the session).
- **The GPU** is shared through the render node only (no master, no
  KMS): one session cannot read another's buffers through it.
- **Sound** is per user already (each session's PipeWire); the same user
  twice is refused by "one session per person".
- **The network:** the per-session servers are not reachable from the
  network; only the broker's port and the media's UDP range are open.

## 5. Capacity

To measure, not to guess, on the target server: per session at idle and
in use, the memory (core, panel, dock, notify and the apps: the dock's
146 MB, §5a, counts twenty times), the CPU, and the encoder's time per
frame. Screens in a room are mostly still: with damage-driven capture
(the core's `copy_with_damage`) a still session encodes nothing. The
hard limits are the encoder's: consumer NVIDIA cards cap concurrent
NVENC sessions; VA-API has no cap but a throughput. Software encoding
(x264, `zerolatency`) as the fallback for a server without a usable
encoder, at a lower rate.

## 6. Phases

- [ ] **Phase 0, a server again.** The station server that the Julas VM
  was, on the hp, the think or a VM on the Proxmox host; one station
  boots and shows a session; the latency measured glass to glass (§9).
  *2026-12-03:* the encoder side is ready for a server with no GPU
  encoder: `orbit-remote-server` falls back to x264 (GL scales and turns
  the picture I420, `gldownload`, x264 `zerolatency` `ultrafast`,
  constrained baseline), or `ORBIT_REMOTE_ENCODER=x264`. Measured on the
  think's Intel UHD 630 render node with the i7: 1920×1080, 22 ms per
  frame median, 27 ms at 95%. The server itself (PXE, LTSP) still to be
  set up, by hand, with the user.
- [ ] **Phase 1, the headless core.** `orbit-core --headless`: the render
  node, virtual outputs only, no seat; started by hand under a seatless
  session (`systemd-run --user` or `machinectl shell`), the remote server
  attached with `--virtual`, a browser using it. Done when a full session
  (panel, dock, an app, sound) is used from a browser with nothing on the
  server's screen.
  *2026-12-03, the core's half:* `orbit-core --headless[=/dev/dri/renderDN]
  [--output WxH@R]` runs (`headless.rs`): a GLES renderer on the render
  node alone (no DRM master, no libinput, no console), dmabuf feedback
  naming that node, virtual monitors only (`HEADLESS-1` from `--output`,
  more by `output NAME create`). Tested on the think beside its own
  session on the other GPU: a GTK client drew (GL), grim copied the
  picture, and the remote server's capture and x264 encode took it at
  1080p. Still to do: a seatless session to start it in, the panel and
  dock under it, sound, the browser end to end.
- [ ] **Phase 2, the broker and the remote greeter.** `orbit-remote-broker`
  on 7311, the greeter session, PAM, `orbit-login --remote USER` (no
  seat, no VT), the handover to the session's server. Done when two
  stations log in as two people and each sees only their own session.
- [ ] **Phase 3, the lifecycle.** Reconnecting to a kept session, logout,
  the station's own power-off, the limits, `orbitctl sessions`.
- [ ] **Phase 4, isolation.** Input devices per session, the UDP ports per
  session, a review of every privileged path the broker opens.
- [ ] **Phase 5, scale.** N simulated stations (the station-like WebRTC
  test client of 2026-10-27, run N times) against one server: the
  capacity table of §5, published.
- [ ] **Later.** Sessions of one application instead of a desktop (a
  station that shows only one program, e.g. a game launcher, the rest of
  the desktop never drawn); accounts from a directory (LDAP or Active
  Directory through `sssd`: PAM makes it free for login, the home
  folders on NFS); a supervisor's view of the room's screens.

**Done when** ten stations (or ten simulated clients) log in as ten
people on one server, each with their own session, sound and input; one
station unplugged leaves the others untouched, and its person finds the
session again from another station.

## 7. Open decisions

- The broker as its own service, or a part of orbit-login (which is root
  and opens sessions already).
- The media's ports: a slice per session or one multiplexed port.
- The greeter session: one per station waiting, or one shared core
  drawing a greet per station (memory against simplicity).
- Whether the web page (a browser as the station) gets the same login,
  or stays pairing with one machine's own session.
