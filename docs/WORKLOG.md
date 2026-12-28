# Worklog

What was done, tried and learnt, by component, newest first. What is still
open lives in `docs/pending.md`.

## Orbit-Aigent — 2026-10-22/23

The voice layer for coding agents (pending §13), from nothing to working
end to end with Claude Code, by the user's voice, in one session.

### What was built, in order

| Commit | What |
|---|---|
| e88760f | Daemon (microphone, voice detection, states, socket, demo) and the panel's sphere, Full 4 × 3 and Mini 2 × 1; CAVA's analysis moved to the new `orbit-audio` crate. |
| 6e1a3f3 | Whisper (whisper-rs, bundled bindings: no libclang needed): wake word and request, pt/en. |
| 79f3879 | The name cut off at the pause after it, found by loudness. |
| e7969ea | Whisper on the iGPU (Vulkan): small for the wake word, large-v3-turbo for the request. |
| 73a91c0 | Claude Code answers, Piper says it, changes asked aloud (MCP permission prompt). |
| 092df4a | Hints for short requests ("que horas são", not "que oração"). |
| ac349b9 | The answer heard over the question; shorter questions; more look-only commands. |
| 262dd30 | Core: `move … to output` (the agent needed it). |
| ebc5db9 | Questions say what a desktop command does; a yes holds for the request. |
| 763d644 | Short yes/no heard right; chained commands asked about whole. |
| 4914f03 | Core: the lock state sent on subscribing. |
| 5a720df | Started by `orbit-session`; deaf while locked. |
| e606e80 | An answer cut short by the wake word ("Jarvis, para"). |
| 4b46e7d | Echo cancelling for speakers (PipeWire, WebRTC) and its own voice ignored. |

### Measurements (hp: Ryzen 7 5825U, Radeon Barcelo iGPU)

- Whisper on the CPU, 8 threads: small 1.4 s with a 10 s encoder context
  (5–7 s with the default 30 s); medium 4–11 s and no better.
- Whisper on the iGPU: small 0.4 s, large-v3-turbo about 1.7–2 s.
- From the end of speech to the answer spoken: about 5–8 s, most of it
  Claude Code (a request with one command ~6 s).
- Piper, kept running: a sentence in 0.2–0.3 s.
- Idle: 0.5% CPU, ~130 MB RAM (the models sit in the iGPU's memory).

### Lessons

- The default microphone was the Bluetooth headset's: it records as a
  phone call (Whisper hears it badly) and, open, drags the headset into
  call mode for everything. Use the USB one (K66), now through the echo
  canceller (`orbit-aigent-mic`).
- The K66 is quiet (speech peaks at −20 to −30 dB): the audio is raised
  before Whisper, and the voice detector asks for 18 dB over the room.
- Whisper's prompt is double-edged: "Ok Jarvis. Ok Orbit." gets the name
  spelt right but leans to English and, written bare, makes it drop the
  name; so it is used only to find the name. Requests get common requests
  as hints; answers get "Sim. Não. Pode. Yes. No.".
- Language detection on a few words is shaky, and the English name pulls
  it to English: the name is cut off before hearing the request, and
  Portuguese wins a near tie, unless both hearings are the same words.
- Whisper's token timestamps are useless with noise (every word at the
  end): the name is cut by loudness instead.
- whisper-rs's own Vulkan feature needs libclang for its bindings; turning
  on whisper-rs-sys's feature alone builds whisper.cpp with Vulkan and the
  bundled bindings do.
- Two "nothing heard" reports were the voice not reaching the K66; the log
  now says the room's level and the loudest sound every 30 s at debug.

### Not tried yet

Speakers (echo cancelling), the lock with the new core, Gemini CLI,
OpenCode and Kimi Code.

## Orbit-Remote-Server — 2026-10-23

The Julas VM became the server: sway, rofi and Sunshine removed, the whole
Orbit stack from the local apt repo, its own home on its disk (the shared
one was the hp's, mirrored, and brought the hp's binaries and SSH keys
along), the session open at boot for remote tests, the TV at 1920×1080@60
(`outputs` mode in core.yaml). The browser on the hp is the client.

- The core took QEMU's VGA card: Smithay gives a card without a render
  node one of another card; the GPU is now one whose render node sysfs
  shows.
- NVIDIA's GBM refuses the LINEAR flag; the linear modifier works.
- nvh264enc was missing from a stale GStreamer registry cache.
- NVENC's first frame takes over a second (its CUDA context).
- Measured: 58 fps at 1080p, 5.0 ms median and 5.6 ms at 95% from the copy
  to H.264 (VA-API on the hp, nested: 7 ms).
- Remote mouse and keys: the core speaks wlr-virtual-pointer and
  virtual-keyboard (Smithay's), the server makes a pointer over the shared
  monitor and a keyboard with the seat's keymap; the page sends moves as
  fractions of the picture and keys by their place. Tested from the hp:
  works.
- The deb build's metapackages name no versions: upgrading means
  `apt-get install --only-upgrade` on every installed `orbit-*`.

### Not tried yet

The latency (the clock photo), the server started with the session, a
client other than Chrome on the hp. Paused here to go back to orbit-core.

## The night of 2026-10-23: the pending list, alone

The user went to sleep and asked for the list to be worked through on the
hp, nested, asking nothing; what needs the user, the hardware or a decision
was left for the morning. The think and the Julas VM were switched off.

- Remote: the core gives the virtual pointer and keyboard only to
  orbit-remote-server (the program at the socket's other end) and keeps a
  remote keyboard's Ctrl+Alt+Backspace and Ctrl+Alt+Fn; no pairing by code
  while the session is locked, the code shown once it is unlocked; the
  session's sound in Opus beside the video; the first frame sent again as a
  key frame once WebRTC connects (a still screen showed nothing).
- A regression found on the way: since NVENC's fix the capture passed GBM's
  implicit modifier on, and VA-API refused it; on AMD and Intel the video
  never negotiated. A buffer made linear by the flag says it is linear.
- Phase 2: virtual monitors in the core (`output NAME create`), placed to
  the right of the local ones; `serve --virtual` gives the client one of
  its size. Monitors turned (`transform:`), scaled (`scale:`, fractional
  scale), set by wlr-randr (wlr-output-management, from niri), shared by
  the portal (`orbit-portals.conf`: the Orbit session had no ScreenCast).
- Phase 3: layouts per workspace (columns, master, monocle, bsp), master's
  ratio and count, sway's named scratchpads.
- Aigent: a chime when woken, Mod+A, the echo canceller in its package.
- Distro: orbit-defaults, orbit-fonts, orbit-ruffle; CI building the debs
  in a Debian 13 container (tried the same way in docker); a clean Debian 13
  resolves `orbit-desktop orbit-studio`.
- The microphone from the station (branch `wip/station-mic`): the server's
  half works (a PipeWire loopback whose source is the session's
  microphone), the station's webrtcbin does not associate its sending
  transceiver with the server's line.

### Lessons

- A nested core ran the default `startup:`: `dbus-update-activation-environment`
  handed the nested display to the user's systemd (the user's portals then
  failed) and `orbit-session` killed the user's panel and dock by name. A
  nested core now runs neither unless `--startup` asks.
- When the user's session locks, a nested window gets no frames and stops
  drawing: screenshots of it are empty. Virtual monitors have their own
  clock; tests draw there.
- `pkill -f` with a pattern in the command itself kills the shell running it.

### Not tried yet (for the morning)

The station for real (sound, the virtual monitor at its size), a browser
with sound, a turned or scaled real monitor, a DRM mode change from
wlr-randr, a real screen share (Meet, OBS), the chime heard.

## The morning of 2026-10-24: the night's work on the real session

The user booted the hp on the night's packages and tried them:

- The boot: everything in place and working.
- The layouts and their shortcuts: right.
- Mod+A: listening and cancelling work, the chime heard.
- A real screen share through the portal: works.

## The hp on the packages — 2026-10-24

Phase A's last part: the hp now runs Orbit from the local repository, as
the think does. Installed orbit-desktop, orbit-remote-server,
orbit-local-station, orbit-aigent and ArtCraft's 14 packages (one by one,
not orbit-studio, which pulls LibreOffice back); LibreOffice purged. What
`install.sh` had put is gone: `/usr/local/bin/orbit-*`, the
`/etc/systemd/system/orbit-login.service` copy (the package's, in
`/usr/lib`, is the one enabled now), `/usr/local/share/orbit-pathfinder`,
and in the home `~/.local/bin/orbit-*`, the menu entries, the portal and
echo canceller configs and the recipes. `/etc/pam.d/orbit-*` and
`/etc/orbit/login.yaml` were the same as the packages'. The PATH trick in
`~/.shell/10-path.sh` now holds on the hp too, so a later `install.sh`
cannot shadow the packages. Not packaged yet: the keyring prompter's D-Bus
service, left in `~/.local/share/dbus-1/services/`.

## Two quick ones — 2026-10-24

- `orbit-prompter` ships its D-Bus service. gcr installs a file of the same
  name for gcr-prompter, so the package diverts it (`dpkg-divert --rename`
  to `.gcr`, undone on removal). The copy in the home had gone stale with
  the move to the packages (it named `~/.local/bin/orbit-prompter`).
- `orbit-aigent` without its diagnostics: the room level now and then and
  the WAV dumps of `ORBIT_AIGENT_DUMP`.
- `orbit-remote-server` started with the session, as the aigent is: by
  `orbit-session`, when `remote.yaml` (the user's, else `/etc/orbit/`'s,
  shipped with `start: false`) says `start: true`; `virtual: true` gives
  `serve --virtual`. Off by default, since it offers the session on port
  7311. On the way: `pgrep -x` sees only 15 characters of a name, so
  `orbit-remote-server` is matched on its command instead.

## The Julas VM and the think like the hp — 2026-10-24

The same set as the hp on both, at 9cc7a2a: orbit-desktop,
orbit-remote-server, orbit-local-station, orbit-aigent, orbit-defaults,
orbit-fonts and ArtCraft's packages one by one.

- think: only the upgrade and the two new packages.
- Julas VM: orbit-studio, LibreOffice, mpv and vlc purged, ArtCraft, GIMP,
  Inkscape and Blender marked manual first. The autoremove that followed
  would have taken the NVIDIA driver's GLX alternatives (`glx-diversions`,
  `glx-alternative-nvidia`, `update-glx`) and yt-dlp: marked manual, kept.
  orbit-apps, orbit-dev and orbit-media stay. From the home: the menu
  entries, the echo canceller's config (the hp's, naming the K66), the
  prompter's D-Bus file (naming a `~/.local/bin/orbit-prompter` long gone)
  and a test build of the server. The hp's `~/.shell/10-path.sh`. The
  server's `startup:` line in core.yaml (backup `.antes-remote-yaml`) is
  now `~/.config/orbit/remote.yaml` with `start: true`.

## orbit-safe — 2026-10-24

orbit-safe and orbit-keys are one app now, `orbit-safe`. It talks to the
keyring over the Secret Service API with gio (a "plain" session, as
pathfinder's import does), so it shows every app's items, not only its own;
codes are items of its own schema (`io.github.julas23.Orbit.Safe.Totp`),
the base32 key as the secret, digits/period/algorithm as attributes.

Opening goes through PAM (`/etc/pam.d/orbit-safe`) on a thread, with each
module's question passed to the card and the answer passed back: so the
password, a code from the phone (pam_google_authenticator) and the
biometric modules (pam_fprintd, howdy) need no code of their own, only a
line in that file. A TOTP gate kept by the safe itself would be weak: its
key would sit in the same unlocked keyring.

Pitfall: a Secret struct `(oayays)` put in a Rust tuple goes out as `v`
(`(a{sv}vb)` refused by CreateItem); the tuples that hold it are built
with `Variant::tuple_from_iter`.

Also seen: the first GTK app after the home moved to NFS took ~40 s to show
its window, fontconfig rebuilding `~/.cache/fontconfig` (the cache was left
out of the copy from the old home).

## X menus and dialogs — 2026-10-26

Bambu Studio's and OpenSCAD's menus (X, override-redirect) opened in the
top-left corner of the eDP-1, not at the pointer. `xev -root -event
substructure` showed they ask for the right place (ConfigureNotify to
417,1170 on the HDMI) before they are mapped; the core placed them at
`X11Surface::geometry().loc`, which in this Smithay is the bounding box
minus the frame extents, starting at 0,0. The place is `last_configure()`,
which Smithay keeps for override-redirect windows.

Their dialogs went behind the main window: focusing a floating (or
monocle) window raised it over its own dialogs, and with focus following
the mouse, leaving the dialog for the bigger parent around it was enough.
A focused window now raises its dialogs over it (in the space and in X),
the pointer leaving a dialog for its parent keeps the keyboard on the
dialog (a click moves it), and a dialog no longer takes its parent out of
maximized.

Reproduced and checked nested with a python-xlib client (`DISPLAY` of the
nested XWayland): a main window, a transient dialog and a menu created at
0,0 and moved to 300,200 before its map, found by colour in a `grim` shot.

## Orbit-Aigent's local voice — 2026-10-27

The user's idea: a local model only for spoken conversation, handing tasks
to the agent. Chosen: Gemma 3 4B, local only (the hp's Vega 8, the Julas'
RTX 3050), llama.cpp's server.

- Colibrì (github.com/JustVugg/colibri) ruled out for the voice: 30–60 s to
  the first token on its 744B models, and 9.5–35 s to read a 512-token
  prompt even on a 30B MoE; it runs no Gemma either.
- Ollama ran on the CPU until `OLLAMA_VULKAN=1`, and rereads the whole
  prompt every turn (4.5–7 s at ~770 tokens); `llama-server` reuses it.
- Gemma 3 needs `--swa-full` for that reuse when the prompt only shares a
  prefix (its sliding window drops the rest); and `-np` slots, one per
  prompt, or a new conversation lands in a slot with nothing cached.
- Sorting while answering went badly (30/52, and it claimed to have done
  things: "Fechei a janela."); as its own one-word question with examples
  as turns, 44/52 with every error the safe way. Its probabilities are no
  help: llama-server reports them before the grammar, and they are 1.000
  for conversations too. Small prompt changes move it between 44 and 50.
- Summing up the agent's answer, it changed numbers in 5 of 8 runs; the
  agent's own spoken answer is said instead.
- Unix socket paths are short (SUN_LEN): a side daemon's runtime directory
  in the scratchpad was too long; `mktemp -d /tmp/aig.XXXX`.

## The session streamed through one port — 2026-12-27

- The remote session from outside with one TCP port: haproxy tells TLS from
  TURN by the first byte (0x16 or 0x00), the page to 7311 and the relay to
  coturn, which reaches only this machine's own video ports
  (`examples/remote/`). The relay's credentials are made for each client.
- A virtual machine's virtio-gpu has a render node but refuses the buffers
  (`CREATE_DUMB: Permission denied`): capture falls back to shared memory
  and x264, 7.5 ms a frame at 1280×720.
- A session without a sound server took the whole pipeline down
  ("Element failed to change its state"): pulsesrc is tried on its own
  first, and the video goes alone.
- Fail2Ban never banned: the server writes to its user's journal, and
  Fail2Ban 1.1 reads only the system's. `backend = systemd[journalflags=1]`.
  `fail2ban-regex` on a line had said it matched; only an attack showed it.
- `systemctl restart orbit-login` with a session open: logind refuses a
  second one on tty1, pam_systemd is optional so the core ran with no
  runtime directory and died, and the unit's failure put a getty over the
  live session. The service now takes back the sessions it finds in /proc
  (`adopt.rs`), and the worker runs nothing logind gave no session for.
  Tried in a copy of the VM: upgrade, restarts, `kill -9`, the core ended.
- Playwright's `keyboard.type` sends shifted characters without Shift:
  `$(` arrives as `49`. The tests type plain names.
