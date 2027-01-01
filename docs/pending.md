# Pending

What is still open across Orbit, in the order we plan to work on it; the
next steps are §0. Details live in `docs/PLANO-CORE.md` (§7.3, §8, §10),
`docs/PLANO-PAINEL.md` and `docs/PLANO-DISTRO.md`.

**Orbit 1.2.1, 2026-12-28:** every package published as 1.2.1+git…
(d471242a), and the ISO `Orbit-Linux_1.2.1-amd64.iso`
(orbit-linux-1.2-20261228-d471242a, sha256 060ba5e6…) on
https://rationalazimuth.com/orbit/, in place of 1.0. That ISO was installed
from scratch on a VM: login, a domain's accounts (one allowed, one refused),
Firefox's policies, Orbit-Read. For the next version: the system's name with
the whole version (`distro/build-debs.sh`, done, not yet in a package).

## 0. Next steps: the action plan (2026-11-15)

The services and the new installer, as planned with the user on 2026-11-15:
the decisions are in §15, the design in `docs/PLANO-DISTRO.md` §6.6 (the
installer) and §12 (the services, with the page, the packages and the
ports). Steps in order; each ends with something usable, tested on the
author's machines, and shipped like every change (commit and push, the debs
built, the local repository synced, the public one pushed, offered as an
`apt upgrade`).

### Step 1 — `orbit-firewall`, on every install

- [x] The package (`distro/firewall/`, 2026-11-15): its own
  `orbit-firewall.service` and `orbit-firewall` command (`start`, `stop`,
  `status`, `check`, `snapshot`), not `/etc/nftables.conf` (the nftables
  package's conffile, with its `flush ruleset`); the `inet orbit` table,
  `input` only, policy drop; the private ranges and the tunnels (`wg*`,
  `tailscale*`) as the local network, CGNAT left out; the VM and container
  bridges accepted (an `accept` in libvirt's or Tailscale's table does not
  save a packet from this one's drop); sets for Fail2Ban's bans; a refused
  file keeps the rules in place, or falls back to the base. Service files in
  `/usr/share/orbit/firewall.d/` (reloaded by a dpkg trigger) and
  `/etc/orbit/firewall.d/`. On the first install, what the machine already
  serves stays open to the local network (`50-this-machine.nft`; on the
  think: rpcbind and Syncthing). Tested live on the think from a network
  namespace (a LAN and a public source) and installed, upgraded, removed and
  purged in a clean `debian:trixie`. Published 2026-11-15 (d6bc50c, with
  `orbit-desktop` and `orbit-remote-server`), from the CI's debs.
- [x] `60-desktop.nft` in it: mDNS, and the unicast answers to SSDP and
  WS-Discovery searches; `orbit-desktop` depends on `orbit-firewall`.
- [x] `10-remote.nft` (TCP 7311) shipped by `orbit-remote-server` already.
- [ ] Done when: after an `apt upgrade` on the hp and the think, nmap from
  the other one sees only what each serves; Docker, libvirt, Tailscale,
  Syncthing, NFS and the remote server still work; a reload leaves the
  other tables alone. The think is done (installed 2026-11-15, its tables
  and network checked); the hp was unreachable that day. (The Julas VM, in
  this test before, no longer exists: the user, 2026-11-15.)

### Step 2 — the "Services" page and its base

- [x] `orbit-base` (`orbit-firewall`, `orbit-services`, `orbitctl`), pulled
  by `orbit-desktop` in their place (2026-11-15).
- [x] `orbit-services` (2026-11-15): the catalogue (a package and a way of
  being on each: a systemd unit, or a program the session starts when its
  YAML says `start: true`), each service's state, its ports read from its
  firewall file, and what on, off and remove take; and
  `/usr/libexec/orbit-services-helper`, run by `pkexec` under the polkit
  action `io.github.julas23.orbit.services`, taking only typed steps for the
  catalogue's packages and units (`install` and `remove` through apt-get,
  with its progress; `unit-on`, `unit-off`), one password for a list, a
  failed step undoing the ones before, `--trial` undoing unless kept.
  apt-get rather than PackageKit: one daemon less, which Debian doesn't
  bring. `orbit-desktop` depends on it. Tried as root on the think (a trial
  undone after 5 s, a kept one, apt's progress, a unit refused); through
  pkexec, by the user on the think once published (addd6a8).
- [x] Orbit-Settings' base (`docs/PLANO-SETTINGS.md` §4, 2026-11-15): the
  pages in a registry (`pages.rs`: group, title, icon, keywords, the option
  messages the search finds), the sidebar in groups with the search on top
  (accents ignored; typing anywhere or Ctrl+F searches; Enter opens the
  first found), each page's address (`orbit-settings services`, with an
  optional `/section`). Pages as wide as each needs (the stack was as wide
  as the widest, so the window overflowed its tile).
- [x] Orbit-Settings, "Services" (2026-11-15): a card per group, a row per
  service (its name, what it does, the ports its firewall file opens, its
  state), a switch, Remove for what can go; the helper in a thread, its
  progress on the row; turning off what lets things in, and removing, ask
  first; a trial shows a bar to keep it, counting down, Undo undoing at
  once (the helper takes `undo` too); the firewall's row lists what each
  file opens. Published (addd6a8) and tried by the user on the think,
  pkexec's password included.
- [ ] The rest of the page: the dependencies between services; firewall, WireGuard and
  dnsmasq-mode changes undone after 30 s without confirmation; bans,
  failed services and new pairings as notifications.
- [x] `orbitctl services` (list, `--json`, `on`, `off`, `remove ID`,
  `--yes`), the same page in a terminal, without orbit-core: asks before
  turning off what lets things in, and to keep a trial within 30 s
  (2026-11-15). Configuring comes with each service's page.
- [x] The first rows, for what exists already: the firewall (what each file
  opens) and Orbit Remote Server (2026-11-15).
- [x] Orbit Remote Server: ICE takes its ports from UDP 7320–7339
  (`ICE_PORTS`, webrtcbin's agent's `min-rtp-port`/`max-rtp-port`; checked
  that the candidates land there), apart from the page's TCP 7311, which
  ICE-TCP's candidates would otherwise share; `10-remote.nft` opens that
  range to the local network. Its warnings and errors also go to the
  journal as `orbit-remote-server` (`journal.rs`, the native protocol), for
  Fail2Ban; the session's log file stays.
- [ ] Done when: the remote server switches on, off and is removed from the
  page and from `orbitctl services` on the hp or the think, a browser on
  the other one pairing with it over the new UDP range. Network-booted
  stations (`orbit-ltsp`) moved to Later: their server, the Julas VM, no
  longer exists (the user, 2026-11-15).

### Step 3 — WireGuard, as a client on the desktop

Revised with the user on 2026-11-15. The home has a public IPv4 (PPPoE,
no CGNAT) and its router, `azimuth`, already serves WireGuard (`wghome`,
10.80.0.1/24): the desktop only connects to a server that exists; serving
the tunnel is the server's, managed from its web panel (the Azimuth
project's). Tailscale left out (the user uses it only in specific cases).

- [x] Orbit-Settings, a Network page (`orbit-settings network`, the start of
  PLANO-SETTINGS' "Network and Wi-Fi"), its VPN part: the WireGuard
  tunnels NetworkManager knows (connect and disconnect without a password;
  connect at start; remove), added from the `.conf` the server made for
  this machine, imported or pasted, left disconnected; all through
  `nmcli`, in a thread. Tried on the think with a made-up tunnel (imported
  as root, listed, connected and disconnected as the user, shown on the
  page, removed).
- [ ] Show whether the server answered (the last handshake): "Connected"
  today is NetworkManager's, also for a server that does not exist; the
  handshake needs root (`wg show`).
- [ ] Done when: the hp, on a phone's hotspot, imports its `wghome`
  configuration from the router's panel, connects, and reaches the think.
- [ ] To decide (the user is thinking it over): Azimuth, the user's own
  home server project (firewall, NAT, dnsmasq, WireGuard, DDNS, Fail2Ban,
  NFS, Samba, media, a web panel with transactional rollback), already
  does the server side Steps 4–7 plan for Orbit. Proposed: Orbit the
  desktop and client, Azimuth the server, the installer's "Server"
  installing Azimuth; until decided, Steps 4–7 stay as they are.

### Step 4 — Unbound and dnsmasq

- [ ] `orbit-unbound` (`40-dns.nft`): recursive, DNSSEC, the LAN and the
  tunnel only; DNS-over-TLS forwarding and RPZ lists as options on its page.
- [ ] `orbit-dnsmasq` (`41-dhcp.nft`): Proxy mode (PXE's proxy DHCP and TFTP,
  no DNS) and Network mode (DHCP, `home.lan` from the leases and the
  reservations, on `127.0.0.1:5300`); IPv4 only; `bind-dynamic`. LTSP's
  dnsmasq folded into it.
- [ ] Done when: in Network mode on a test LAN, a machine gets an address and
  answers as `<name>.home.lan`, also from a tunnel peer; Proxy mode still
  boots the stations.

### Step 5 — Fail2Ban and SSH

- [ ] `orbit-fail2ban`: `backend = systemd`, `nftables-allports` into the
  Orbit table, short bans (10 min); the `sshd` jail and `orbit-remote`
  (`remote: <peer> gave a wrong code (n of 5)`); bans listed and lifted on
  its page.
- [ ] `orbit-ssh` (`15-ssh.nft`): keys only after the first one, the LAN and
  the tunnel only.
- [ ] Done when: five wrong pairing codes from a test machine ban it, the
  page lifts the ban.

### Step 6 — Storage

- [ ] `orbit-samba` (TCP 445), `orbit-nfs` (NFSv4, TCP 2049), `orbit-smart`
  (smartmontools, warnings through orbit-notify).
- [ ] `orbit-syncthing` (`syncthing@USER`, TCP/UDP 22000, UDP 21027, its API
  on `127.0.0.1:8384`; global discovery, relays and usage reports off): one
  folder per Android device (Syncthing-Fork) in `/srv/shares/<user>/<device>`
  with versioning on.
- [ ] Done when: a phone's photos reach the server through the tunnel, away
  from home; a share opens from Android's file manager and from Orbit-Files.

### Step 7 — the containers

- [ ] `orbit-containers`: Podman through Quadlet (`/etc/containers/systemd/`),
  the `orbit` container network, images by exact version, updates only
  when asked with the release notes shown and a snapshot first; data
  outside the containers (`/srv/media` read-only, `/srv/photos`,
  `/srv/cloud`, `/var/lib/orbit-<service>`); no published ports.
- [ ] `orbit-proxy`: Caddy in front of them, `tls internal` (the local CA),
  one `Caddyfile` block per service on; the root to the certificate store,
  Firefox's `policies.json`, the other Orbit machines with the tunnel's
  config, and phones as a file and a QR.
- [ ] `orbit-navidrome` (4533), `orbit-jellyfin` (8920; `/dev/dri`; the host
  network with its DLNA plugin), `orbit-immich` (2283; machine learning
  switchable), `orbit-nextcloud` (8380; PostgreSQL, Valkey, its cron as a
  timer, `/srv` folders as external storage).
- [ ] Each Android app tried with the local CA (Android 7+ apps ignore user
  CAs unless they opt in); Let's Encrypt through the DNS challenge if one
  refuses.
- [ ] Done when: Feishin and a Subsonic app on a phone (through the tunnel)
  play Navidrome's music, a Jellyfin app plays a video, the Immich app
  backs up a photo, the Nextcloud app opens a file — all over HTTPS.

### Step 8 — servers without a graphical session

- [ ] `orbit-base` alone on a machine: a console login, `orbit-ssh` on,
  everything through `orbitctl services`.
- [ ] Orbit-Settings managing another machine over SSH (running `orbitctl
  services --json` there): no new daemon listening.
- [ ] Done when: a headless VM is set up entirely from the think's
  Orbit-Settings through the tunnel.

### Step 9 — `orbit-install`

- [ ] Started from inside the Live (2026-11-21, the user): no *Install
  Orbit* boot entry; the Live session has `orbit-install` in the menu, the
  dock and on the desktop, like Calamares. The boot menu keeps Orbit Live
  and the advanced options, the debian-installer there only until
  `orbit-install` covers every layout of PLANO-DISTRO §6.4.
- [ ] The keyboard on the installer's screen: the Live's layout preselected,
  a field to try it, and the password typed with it; written first in
  `/etc/default/keyboard` (testers of the ISO could not log in after
  installing: the debian-installer forced US without asking). The
  debian-installer asks for it and keeps it first since 2026-11-21
  (11afdec); `orbit-install`'s own screen still to do.
- [ ] Detection (disks, network cards and their addresses, a DHCP that
  answered, the GPU), the proposal table, the one screen (Desktop / Server
  preselected, the multimedia kit, "Without a graphical session", user,
  password, name, "Change…").
- [x] The install steps taken out of the debian-installer for both to share
  (2026-11-21, 492fa64): `distro/install/steps.sh` (subvolumes, the
  encrypted /home, the kept /home, systemd-boot and UKIs, snapper, apt,
  locale, keyboard), called by `late.sh` and `95orbit-finish`; and
  `orbit-install-backend`, the root half of `orbit-install` (a checked plan
  file, the password on stdin, the whole disk partitioned, the Live's
  squashfs copied, the live packages dropped, the user made, progress on
  stdout).
- [ ] What the backend does not do yet: BIOS, and a kept `/home` (both still
  the debian-installer's); the purpose's services switched on through
  `orbit-services-helper`; the desktop packages dropped for a headless
  server.
- [ ] The router role (two cards, one public): NAT and the `forward` chain
  in `orbit-firewall`.
- [ ] Done when: each case of the proposal table installs in a VM without a
  manual step, and an existing `/home` survives every one.

### Step 10 — the panel

- [ ] The `network` module showing the firewall's and the tunnel's state, a
  click opening the "Services" page.

### The Orbit-Settings track

Every setting of a desktop in Orbit-Settings, covering what GNOME 48, KDE
Plasma 6, XFCE and Unity offer, minus what is exclusive to one of them (no
KDE Connect, no online accounts): `docs/PLANO-SETTINGS.md`. Its base comes
with Step 2; the phases then run alongside the steps above.

- [x] Phase A, batch A1 (2026-11-15): About (the computer's name through
  hostnamed, hardware from /proc, /sys and pci.ids, the versions, a report
  to copy), Date and time (timedated: the zone, searched in its list, and
  NTP), Region and language (localed: the language and the formats; only
  the languages generated here: adding one, through the helper, later).
  Seen on the think.
- [x] Batch A2 (2026-11-15): the Network page's Wi-Fi (the radio on or off,
  the networks in reach, strongest first, the list NetworkManager has shown
  at once and a scan asked for after, since one takes seconds; connect,
  disconnect, forget; a hidden network) and wired (each cable, connect and
  disconnect), "Advanced…" opening nm-connection-editor. A new network is
  joined through NetworkManager's D-Bus (AddAndActivateConnection) as this
  user's connection: no administrator's password, and the key never on a
  command line where `ps` would show it. Seen on the think; joining a new
  network and disconnecting the one in use left for the user to try.
- [x] Batch A3, Power (2026-11-15): the profile (power-profiles-daemon,
  now a Recommends of orbit-settings; the think has none and the page says
  so); idleness: locking, suspending on mains and on battery (new in the
  core: `idle_suspend`, `idle_suspend_battery`, by machine, a video or a
  fullscreen window holding it, logind's Suspend from a thread), and the
  effects (on, off on battery, off); the battery when there is one
  (UPower: charge, state, time left, health, the charge limit through
  EnableChargeThreshold); the power key and, with a lid, closing it on
  battery and on mains (logind, through the helper's new `logind KEY
  VALUE` step: /etc/systemd/logind.conf.d/50-orbit.conf, logind
  reloaded). Seen on the think (no battery, no lid); the battery, the lid
  and suspending when idle to try on the hp.
- [x] Batch A3, Bluetooth (2026-11-15): the adapter (on, visible), my
  devices (connect, disconnect, remove, battery) and devices nearby (with
  a name; searched for while the page is shown, the search stopped when it
  goes), pairing then trusting and connecting; the page's own BlueZ agent
  (not the default, so it answers only its own pairings) asks to confirm
  a passkey or for a PIN; the lists follow BlueZ's signals. Seen on the
  think (the search found devices, stopped on closing); pairing a real
  device left for the user to try.
- [x] Batch A3, Sound (2026-11-15): the output and the input (which one,
  volume, mute; outputs' monitors left out), the applications playing (a
  volume each) and the cards' profiles, over PipeWire's PulseAudio
  protocol in pure Rust (no pactl), following the server's events: rows
  built again only when a device or stream comes or goes, values set in
  place otherwise, a slider the user just moved left alone. Seen on the
  think with its real devices (volumes not touched). orbit-app's catalogs
  test now also refuses a message written twice (the page's title first
  took the wallpaper's `settings-sound`).
- [x] Batch A4 (2026-11-15), all written to core.yaml or keys.yaml (only the
  keys changed, the rest kept) with the core reloaded: Keyboard (layouts
  from XKB's list in order, switching, Compose, repeat; from
  /etc/default/keyboard when core.yaml has none); Mouse and touchpad
  (speed, acceleration, natural scrolling, left hand; with a touchpad, by
  udev: tapping, off while typing, right click, scrolling, middle click,
  three-finger swipes); Windows and areas (layout and the master's share
  and count, focus following the mouse, gaps, border, corners, border
  colours, shadows, animations, the areas' grid, window rules listed,
  removed, added for a program typed or open now); Shortcuts (the
  modifier; every shortcut in force with what it does in words, a new
  combination pressed, one taken asking first, restore, remove, add). The
  default shortcuts moved from orbit-core to orbit-ipc (`keys::DEFAULT`),
  where both read them. Seen on the think, core.yaml and keys.yaml checked
  untouched by just opening the pages; changing them left for the user.
  A5 done 2026-11-15: Appearance (light or dark, accent, GTK theme, icons,
  cursor and size, the three fonts, scale, smoothing, hinting, through
  GSettings' org.gnome.desktop.interface; the cursor into core.yaml too);
  Panel (edge, monitor, reserved space, the layout grid; modules moved,
  sent to another part, removed, added; the module list now
  `orbit_common::config::PANEL_MODULES`, shared with the panel's editor);
  Dock (edge, alignment, monitor, icon size, reserved space; launchers
  moved, removed, an installed application or a separator added); both
  restart through orbit-session. Notifications (do not disturb over
  orbit-notify's D-Bus; seconds on screen by urgency, bubbles at once,
  history size, monitor, the never-kept programs, whose default moved to
  `orbit_common::config::NOTIFY_NO_HISTORY`; orbit-notify is restarted to
  read its file, its history stays on disk). Default apps and startup
  (browser, mail, files, text, PDF, images, music, video and any type by
  extension, through GIO into mimeapps.list; the terminal in core.yaml;
  the `login:` list, removed and added line by line so its comments stay,
  an added command optionally only on this machine and after a delay).
  Pages now scroll sideways in a narrow tile instead of cutting the title
  bar (the window's minimum width 267 px), and `short_dropdown` keeps long
  names from widening a page. Left from the plan's rows: do not disturb on
  a schedule and per-program notification options (orbit-notify work
  first), and XDG autostart (`~/.config/autostart`), which orbit-core does
  not run yet. A6 done 2026-11-15: Users and groups. One's own name and
  picture through AccountsService (accountsservice now a dependency of
  orbit-settings; the picture cut square, 256 px; the greet now looks at
  AccountsService's picture before `~/.face`), one's own password through
  `passwd` on a pseudo-terminal (PAM: pwquality's rules, the encrypted
  /home's keyslot follows). The rest through a new root helper,
  orbit-accounts-helper (package orbit-services, its own polkit action
  io.github.julas23.orbit.accounts): people added (full name, login,
  administrator, password) and removed (files kept or deleted), another's
  password (chpasswd, so PAM too), administrators (the sudo group), groups
  added, removed (only those made for people) and who is in them, the
  session opened at boot (`user:` of /etc/orbit/login.yaml). The helper
  refuses removing oneself, the boot user, or the last administrator.
  Tested on the think: the page, a wrong current password refused by the
  real passwd (/etc/shadow untouched); not yet with AccountsService
  running nor the helper installed (after the upgrade). Left: fingerprint
  and face (with orbit-safe and the greet, §3). A7 done 2026-11-15: a
  right click opens the module's Settings page: network → Network,
  bluetooth → Bluetooth, battery → Power, volume → Sound (mute moved to
  the middle click); the keyboard's layout list, the notifications' panel
  and the monitors' editor (still the only place that arranges monitors)
  got a line opening their pages. A module's `editor:`/`manager:` set in
  its YAML still wins. Orbit-Settings is always started, not focused: an
  open one turns to the page asked for. Phase A is complete; its "done
  when" (nothing daily needs a hand-edited YAML) is for the user to judge
  on the hp and the think.
- [ ] Phase A, daily use: Network and Wi-Fi, Bluetooth, Sound, Power,
  Appearance, Keyboard, Mouse and touchpad, Date and time, Region and
  language, Users and groups, Panel, Dock, Windows and areas, Shortcuts,
  Notifications, Default apps and startup, About; the panel's modules
  opening their pages on a right click. Done when nothing daily on the hp
  and the think needs a hand-edited YAML or an outside tool.
- [ ] Phase B, in batches. B1 done 2026-11-15: Lock screen (lock and
  monitors-off after, from core.yaml as the Power and Monitors pages
  write them; the effects; greet.yaml's new `people` hiding the others
  below the card; lock now) and Privacy (recent files kept or not and for
  how long, cleared; the trash and the user's temporary files emptied of
  old ones by `orbit-settings housekeeping`, run by the user unit
  orbit-housekeeping.timer the page enables, going by each trash item's
  deletion date; GNOME's org.gnome.desktop.privacy keys hold the choices;
  the portals' permission store listed and revoked). Left: a lock-screen
  picture of its own (core work: the greet shows the wallpaper), the
  location service (geoclue not installed). B2 done 2026-11-15: Updates
  (what an upgrade would bring, from apt's simulation without root;
  orbit-services-helper's new `refresh`, `upgrade` and `auto-updates
  off|security|all` steps, apt's progress on a bar; unattended-upgrades
  installed when turned on, its origins in
  /etc/apt/apt.conf.d/52orbit-unattended-upgrades; the repositories and
  apt's recent history, read only). No PackageKit: apt through the helper,
  as the Services page installs. B3 done 2026-11-15: Network drives (the
  GTK bookmarks with a remote address, so Orbit-Files and every file
  dialog share them; SMB, SFTP, NFS, WebDAV, FTP added from server,
  folder and user; connected through GVfs with its own password dialog
  and the keyring; connect at login listed in drives.yaml and mounted by
  `orbit-settings drives --mount`, which the page keeps in core.yaml's
  `login:` while one is listed) and Storage (each disk's space, the home
  folder's folders measured when asked). Left: drives for every user at
  boot (systemd mounts through the helper), and what to do when a pen
  drive, camera or phone is plugged in (nothing of Orbit's automounts yet;
  udiskie does on the user's machines). B4 done 2026-11-15: Printers and
  scanners through CUPS's tools (lpstat; my default, paper and two-sided
  per person with lpoptions; the queue and cancelling; a test page;
  printers found by `driverless` or typed, added with `lpadmin -m
  everywhere` and removed, which the lpadmin group may do;
  system-config-printer as "Advanced…"; SANE's scanners with sane-utils).
  No printer here to try it on. B5 done 2026-11-15: Boot (the helper's new
  `boot-info`, `boot-timeout`, `boot-default` and `snapshot` steps:
  systemd-boot's menu time and default entry, snapper's snapshots listed
  and taken; reading asks for the password, so the page reads when asked;
  restart into the boot menu through logind). Left: going back to a
  snapshot (the distro's UKI hook of PLANO-DISTRO §6.4 comes first), the
  boot theme (Plymouth). B6 done 2026-11-15, what B1–B5 left: the lock
  screen's own picture (core.yaml `wallpaper.lock`: the core shows it sharp
  under a lighter veil instead of the wallpaper blurred; Lock screen page,
  "Picture"); the location service (Privacy: on or off and how precise,
  GNOME's org.gnome.system.location; geoclue installed from the page when
  missing, now a Recommends; its agent is `orbit-settings agent`, let in by
  /etc/geoclue/conf.d/90-orbit.conf); what a pen drive, a disk, a camera
  or a phone does when plugged in (Storage: open in Files, only connect,
  nothing, in media.yaml, done by `orbit-settings agent`, kept in
  core.yaml's `login:` by the pages and in the new users' skel; udiskie in
  `login:` is pointed out and can be left out); network drives for every
  user at boot (Network drives: SMB or NFS as a systemd automount under
  /mnt, the helper's `system-drive` and `system-drive-remove` steps, the
  SMB password on the helper's standard input into a root-only file under
  /etc/orbit/drives, cifs-utils or nfs-common installed when missing);
  the boot theme (Boot: Plymouth's themes, the helper's `boot-theme`, the
  initramfs made again). The helper's `install` also takes a short list of
  packages the pages need (`EXTRA_PACKAGES`: geoclue, orca, wvkbd, fwupd…).
  Seen nested: the pages, the lock picture made for the lock. Not tried: a
  real pen drive or phone, geoclue with an app asking, an SMB or NFS drive
  at boot, changing the boot theme (root). Left: going back to a snapshot
  (the UKI hook first). B7 done 2026-11-15, going back to a snapshot:
  the helper's `rollback N` (snapper's own, `--ambit classic`: a
  read-only copy of the system now, a writable one of N made the btrfs
  default), then the ESP's UKIs made again by kernel-install from the
  kernels inside the new default (those it lacks removed first, for room:
  a UKI is ~150 MB on a 1 GiB ESP), and the system left behind gets
  `orbit-previous.efi` (ukify; its running kernel, `rootflags=subvol=` of
  its subvolume, sorted after the others by IMAGE_ID) as the way back
  from the boot menu. Started from that entry, the Boot page says so and
  offers `rollback current` (keep this one). A failure after the default
  changed puts the old default and its UKIs back. A `snapper rollback` by
  hand does the same through the snapper plugin
  `/usr/lib/snapper/plugins/50-orbit-boot` (helper `uki-sync N`, only for
  the default). Boot page: a "go back" button a snapshot, which one
  starts, a restart offered after. Tried on the think: boot-info (running
  and default `/@`), the refusals, ukify making the previous UKI (1 s);
  not yet a real rollback and restart. Left from §6.4: snapshots booted
  read-only from the menu (overlay in memory), the greet's "go back".
  Found on the think meanwhile: systemd-boot does not count tries there
  (the UKIs stay `+3`, `systemd-bless-boot status`: "Couldn't determine
  boot state"), so §6.3's fallback to the older kernel is not working.
  Phase B's "done when" (an SMB folder at login, a network printer added,
  an update installed, all from Orbit-Settings) is for the user to try.
- [ ] Phase B: Network drives, Printers and scanners, Storage, Privacy,
  Updates, Lock screen and login, Boot. Done when an SMB folder mounted at
  login, a network printer added and an update installed all go through
  Orbit-Settings.
- [ ] Phase C: Accessibility (with the orbit-core work it needs), Devices,
  the advanced YAML editor. Done 2026-11-15, all three, to be tried:
  - C1, the advanced editor (page `advanced`): every YAML of
    `~/.config/orbit` and `modules/` as text, core.yaml first; saved only
    once it reads (YAML; core.yaml by the new `orbit-core --check FILE`,
    which a bad file would otherwise send to the defaults; panel and dock by
    their types; keys.yaml as combination → command), the error's line
    underlined and the cursor on it; written through a file beside it, the
    core told to reload core.yaml and keys.yaml; Ctrl+S; changes asked about
    before another file opens.
  - C2, Accessibility (page `accessibility`). The core (`a11y.rs`, core.yaml
    `accessibility:`), working at the lock too since the keys go through it
    before the greet: sticky keys, slow keys and bounce keys (ms), mouse
    keys (X's and GNOME's keypad with Num Lock off), the magnifier (`zoom`,
    around the pointer; IPC `zoom in|out|off|toggle|F`, Mod+Alt+8, Mod+Alt+=,
    Mod+Alt+-; screen copies not zoomed), the visual bell
    (xdg-system-bell-v1, Wayland programs only), and the virtual keyboard
    protocol opened to /usr/bin/wvkbd-* and squeekboard. GNOME's keys for
    the applications: text size, high contrast, less motion (animations
    off in the core too), the pointer's size. The on-screen keyboard
    (wvkbd-mobintl, installed from the page, kept in `login:`) and the
    screen reader (Orca, installed from the page; `orbit-settings
    screen-reader on|off|toggle`, Mod+Alt+S, kept in `startup:` so it reads
    the greet). An older orbit-core refuses a core.yaml with
    `accessibility:` (unknown key): the two ship together.
  - C3, Devices (page `devices`): Thunderbolt devices allowed (bolt's
    EnrollDevice), the graphics cards (switcheroo-control), the screen
    turned with the machine (`devices.yaml` `auto_rotate`; `orbit-settings
    agent` claims iio-sensor-proxy's accelerometer and turns eDP/LVDS/DSI
    with `output NAME transform`, as Mutter maps the orientations), the
    firmware (fwupdmgr: devices, updates, `update -y --no-reboot-check`).
    Each service missing is offered for installation (the helper's
    EXTRA_PACKAGES).
  Seen nested: the three pages drawn, the editor's file read, every `zoom`
  command answered; unit tests for the key filters, mouse keys, zoom, the
  editor's checks. Not tried: any of the key filters, mouse keys, the
  magnifier's look or the bell with real input; wvkbd, Orca, bolt,
  switcheroo, the accelerometer and fwupd (none installed on the think);
  which way 90 and 270 turn a real panel. Left: colour profiles (colord;
  the core applies none to a monitor yet), the on-screen keyboard over the
  greet (only the greet is drawn while locked), X programs' bells, sticky
  keys turned off by two modifiers pressed together.
  - C4, done 2026-11-15, what C1–C3 left: colour profiles (core.yaml
    `outputs: NAME: { profile: FILE }`, the new `icc.rs` reads the ICC's
    calibration curves, `vcgt` table or formula, into the monitor's gamma
    ramp; a night light holding the ramp gives it back to the profile's;
    Monitors page: a profile a monitor, the display ones of
    ~/.local/share/icc, colord's store and /usr/share/color/icc, or one
    from a file copied there; programs that manage colour are not told,
    colord is not involved); the on-screen keyboard over the lock (a layer
    surface of wvkbd/squeekboard is marked when made, drawn over the greet
    or the locker and given the pointer and touch while locked, its keys
    reaching the greet; touch while locked reaches it alone); X programs'
    bells (XWayland 24.1 has no xdg-system-bell: a connection of the
    core's own takes XKB's BellNotify); sticky keys off by two modifiers
    pressed together (`accessibility: sticky_keys_two_off`, on by default
    as GNOME's; off until the config is read again, a notification says
    so; a switch on the Accessibility page). Seen nested: wvkbd drawn over
    the locked greet, the bell from `xkbbell` and from an xterm's `\a`,
    the profile row and core.yaml's `profile` read back, `--check` taking
    it; unit tests for vcgt, the two keys and the profile files. Not
    tried: a profile on a real monitor (DRM), typing the password on wvkbd
    with a real click or touch, the two keys with a real keyboard.

### Later

- [ ] Alexa (§15).
- [ ] Network-booted stations as a service (`orbit-ltsp`: `distro/ltsp/`
  packaged, `30-ltsp.nft`, a row on the page), once there is a server for
  them again: the Julas VM that served the PC and Raspberry Pi 4 images no
  longer exists (2026-11-15). The station images' build scripts stay in
  `distro/ltsp/`.

## 1. Done 2026-10-22

- [x] Core: a minimised window goes back to the workspace it left (`minimized_from`).
- [x] Core + `orbit-ipc`: the `lock` IPC event (`{"change": "locked" | "unlocked"}`).
- [x] Panel: `sway::listen` (events with their body), plus the changes in `weather_data.rs` and `windows.rs`.
- [x] Core bug: the pointer looked different over Ghostty (GTK's Adwaita, not the core's Breeze_Light) and clicked beside the arrow (a hotspot left behind when GTK moved its image with `wl_surface.offset`). Fixed with `cursor-shape-v1` (shapes drawn from the core's theme) and the hotspot following the offset; verified on screen 2026-10-22.
- [x] Core: shortcuts in `~/.config/orbit/keys.yaml` (`keys.rs`; combination → IPC command, `none` removes, `$terminal`/`$launcher`/`$run`), plus `kill --force`. More shortcuts to be listed by the user.
- [x] New `orbit-run` (Mod+R): type a command and run it; Tab completes programs then files, Up/Down history, Esc closes.
- [x] Test, then commit.

## 2. Real tests not done yet

- [x] Two-user switch (§7.3 step 10): verified 2026-10-22, including the other user logging out (cc91c07).
- [x] Suspend and resume (`sleep.rs`).
- [x] polkit: wrong password and cancel.
- [x] Keyring prompter (verified 2026-10-22): copy `data/dbus/org.gnome.keyring.SystemPrompter.service` to `~/.local/share/dbus-1/services/` and test with a real app.
- [x] Dock: drop an item off the dock under orbit-core's pointer grab, and type in the app search.

## 3. Login and biometrics (§7.3 step 11)

- [ ] Set up biometrics in Orbit: fingerprint (fprintd) and face, the same way.
- [ ] Review the face recognition script that today runs only in the greeter.
- [x] `orbit-remote-server` pairing allowed only while the session is unlocked (2026-10-23, §9).
- [x] orbit-greet chooses between the full local desktop and the remote desktop (§9; done 2026-10-23, fb6deb3).

## 4. Core

- [x] Floating windows: dialogs (X and Wayland) float at their own size, centred over their parent; `floating enable|disable|toggle` (Mod+Shift+Space, Mod+Esc); Mod+drag leaves a floating window where it is dropped. Verified on screen 2026-10-22.
- [x] Arrow shortcuts: Mod+↑ maximize, Mod+↓ restore, Mod+←/→ snap to a half; Alt+arrows focus that way, Mod+Ctrl+arrows move that way (other monitor, then the neighbouring area of the 2×2 grid; nothing at its edge). Verified on screen 2026-10-22.
- [x] Switching: Ctrl+Alt+arrows walk the areas; Alt+Tab (last used first, while Alt is held) on the workspace, Alt+Shift+Tab on every workspace; Mod+Tab the window cards (Looking Glass style, in perspective, over the blurred screen). Verified on screen 2026-10-22.
- [x] Blur: under the panel's confirmation dialog (`blur_layers`, done by the core — no screencopy for grim), and the lock's blur now runs ahead of the black so it shows.
- [x] Mod+right-drag resize: a floating window by the corner nearest the pointer (a snapped one floats first); a tiled one moves the line to the neighbouring column (column weights); the clients' own frame edges too (xdg and X). Mod+Esc toggles floating, as Mod+Shift+Space. Verified on screen 2026-10-22.
- [x] Screen capture for clients (`wlr-screencopy`, `screencopy.rs`): Orbit-Blink and grim work on orbit-core; refused while locked. Nested-tested 2026-10-22; installed, awaiting a session restart.
- [x] Screencopy with damage: `copy_with_damage` waits until the monitor changed since the client's last copy and says what (a tracker per client, monitor and region, looked at after each frame drawn); nested-tested with orbit-remote-server's `capture`: 1.3 fps on a still screen (2026-10-23).
- [x] Rotated monitors: `transform:` per monitor in `core.yaml` (sway's names), applied on connecting and on `reload` (which now lays the monitors out again too), and told over IPC. The corners' shader works in the element's own pixels, before the monitor's turn (the nested window already draws turned, `flipped-180`, with right corners) (2026-10-23). Not tried on a real turned monitor; screencopy of a turned one (grim, the remote server) not checked.
- [x] Phase 2, fractional scale: `scale:` per monitor in `core.yaml` (0.5 to 4, applied on connecting and on `reload`), `wp_fractional_scale_v1`, and each window and layer told its monitor's scale after that monitor's frames (a window on two, the one its middle is on). Nested at 1.5: GTK gets `preferred_scale(180)` and draws sharp (2026-10-23).
- [x] Phase 2, screen sharing through the portal: `orbit-portals.conf` (screencasts and screenshots by xdg-desktop-portal-wlr, secrets by GNOME Keyring, the rest by GTK); without it an Orbit session offered no ScreenCast at all. In `orbit-defaults` and put by `install.sh`; on the hp the portal now offers ScreenCast and Screenshot (2026-10-23). A real share verified on the hp (2026-10-24); with no slurp, xdpw picks a monitor by itself.
- [x] A nested core leaves `startup:` and `login:` out unless `--startup` asks: the default ones handed its display to the outer session's systemd and D-Bus (the outer portals then failed) and `orbit-session` took the outer panel and dock (2026-10-23).
- [x] Phase 2, `wlr-output-management` (ported from niri): wlr-randr, kanshi and nwg-displays see every monitor with its connector's modes, and set mode, place, turn and scale for the session (as `outputs:` would; the file is left alone); switching one off fails, not done yet. Nested with wlr-randr: a virtual monitor's mode and scale and the window's turn applied (2026-10-23). Not tried: a mode change on a real monitor (DRM `use_mode`).
- [ ] Phase 2: hotplug, a monitor switched off, VRR/tearing. Done when the hp gets a full day without going back to sway.
  - [x] VRR: `adaptive_sync: true` per output in core.yaml and `output NAME adaptive_sync on|off` (2026-11-08). Not tried on a FreeSync monitor.
  - [x] Monitors off (DPMS): `output NAME|* power|dpms on|off|toggle` (swayidle's), and by themselves after `idle_off` seconds (default 900; locked, a minute), a video playing keeps them on; any input brings them back (2026-11-08). Not tried on the hp yet.
  - [ ] Turning a monitor off through wlr-output-management (out of the layout, not DPMS); tearing-control.
- [x] Phase 3, layouts: each workspace has its own, `columns` (as before), `master` (55% for the first, the rest stacked), `monocle` (one at a time, the focused on top) and `bsp` (bspwm's spiral); `layout NAME` and `layout next` (Mod+Ctrl+Space), `layout:` in core.yaml for new workspaces, the name in get_workspaces (2026-10-23, nested-tested on a virtual monitor; verified on the hp 2026-10-24).
- [x] Phase 3: `master_ratio` and `master_count` in core.yaml; named scratchpads as sway's, `[app_id=…] scratchpad show`: hidden, the window comes floating over the workspace in front; in front and focused, it goes back (2026-10-23, nested-tested).
- [ ] Phase 3: the `scroll` layout (niri's columns that scroll). (Tags left out on 2026-10-22: maybe in a later major version.)
- [x] Phase 4, effects off on battery: `effects: auto` (the default) leaves out the lock's eyes and the blur behind confirmations while on battery (mains looked at every 10 s); `on` and `off` force it (2026-10-23). Not seen yet on battery.
- [ ] Phase 4: animations, shadows, blur, gestures, overview.
  - [x] Shadows under floating windows (`shadows: floating|all|none`, `shadow_color`, `shadow_size`; a shader as the border), new windows fade in (`animations`, off with the effects on battery), three-finger swipes walk the areas (`gestures`) (2026-11-08, shadows seen nested).
  - [ ] Blur behind translucent windows, the overview (an exposé of the areas), animated moves.
- [ ] Phase 5: `orbit-remote-server` (§9, phase 1 working 2026-10-23), Jarvis wallpaper, orbit-aigent integrated with the core, own monitor settings (done in Orbit-Settings, §14); the password app is
  `orbit-safe` (§8).
- [ ] Multi-GPU (found on the think 2026-11-10): the core opens one DRM device only (`ORBIT_DRM_DEVICE` picks which); a monitor on the other card (the Intel's HDMI) is ignored. Smithay's GpuManager/MultiRenderer, a DrmDevice per card, rendering on one and copying to the other. Worked around on the think with both monitors on the RX. A milestone of its own (review 2026-11-23): it touches buffer allocation (gbm/DMA-BUF) and the render path, so it should not hold anything else back.
- [x] Failures kept apart (review 2026-11-23): the panel, the dock or any client crashing must leave the session whole. Done 2026-12-03 (08f605c): `orbit-supervise NAME COMMAND…` restarts the panel and the dock (started by `orbit-session` under it), gives up with a critical notification after 5 crashes in 5 minutes; untested on a real crash in a session. Was: `orbit-session` starts each once and nobody brings them back (the panel's segfault on 2026-11-11 left the think without one until it was started by hand); a supervisor in `orbit-session` (or user units) that restarts them, with a limit so a crash loop stops.
- [ ] Edge cases tested on purpose, not only met in daily use (review 2026-11-23: daily use tends to work around a bug instead of isolating it): a monitor unplugged and replugged, a mode change, suspend and resume, the network lost under the remote edition, the local voice's server busy. A short script per case, run before a release.

## 5. Panel

- [x] Uniform clicks for the old status modules (network, keyboard, battery, notifications): left the quick part, right the full one, the wheel a value (2026-10-22).
- [ ] Segfault on monitor hotplug (2026-12-03: not reproduced in a headless core — its monitor removed, back 7 s later, the panel moved to the other output and back, alive; the supervisor now restarts it if it dies; still to try with a real HDMI cable on the think) (the think, 2026-11-11, in libgobject): the HDMI monitor dropped its signal and came back 7 s later, and the panel died; dock and notify survived. Probably a reference kept to the GdkMonitor or layer-shell window of the output that went away. Handle an output removed and added (drop and recreate its window); the restart above covers what is left.
- [x] Workspace 4's colour (done 2026-12-03, ccdddb5) (the user, 2026-12-03): `orbit_area4` is grey (`#3a3f47`, light `#6b7280`) beside area 1's dark blue (`#1b3358`), and the two are hard to tell apart; area 4 white, in the workspaces module and on the window list's buttons (`.windows .window.area-4`), in `data/palette-dark.css` and `data/palette-light.css`.
- [x] Calendar's right-click menu: the time zone, as the clock's menu has (the user, 2026-12-03; it exists, checked in the code 2026-12-03). The rest of the user's list for the weather, calendar, clock and spectrum modules was checked in the code and exists: a left click on the weather opens the full card that any click closes, a right click refresh, place, interval and icons; the calendar and the clock open the agenda over every window (Google and Outlook through their ICS links, read only), the clock's menu its settings, refresh, zone, world clocks and look; the spectrum's left click the next look, its right click looks, colours, rate and refresh.
- [ ] The agenda writing back to Google Calendar and Outlook (today read only, from their ICS links): only if wanted; it means OAuth and each one's API.

## 5b. The user's improvement list (2026-12-03)

- [x] The agent knows the desktop: the focused window, the terminal's working directory, the selection when the request speaks of it (77243f3). Not tried by voice.
- [x] Answer profiles: `auto` (by the focused window), `programming`, `conversation`; `orbit-aigent profile NAME` and the panel's sphere menu (77243f3).
- [x] The station's link numbers over the video, Ctrl+Alt+I: rtt, frames, bitrate, losses, jitter, the decoder and the server's encode time (a5bcfd2). Not tried on a station.
- [x] Session modes: presentation (no effects, screen kept on, notifications held) and focus (notifications held), Mod+Alt+P / Mod+Alt+F, the session module's right click (1fa34c8). Not tried in a real session.
- [x] Quick diagnosis: `orbitctl health [--json]` (08f605c).
- [ ] A quick switch between the local and the remote session: today each has its own console (Ctrl+Alt+F-keys); the real switch comes with several sessions (`docs/PLANO-MULTISESSION.md`).

## 5a. Dock

- [x] Adding a separator did nothing when the right click was on a gap or a separator: it went to the end of the list, where a separator does not show. Now it goes where the pointer is (launchers and AppImages too); tested nested (2026-10-23).
- [ ] Separators still fail on the installed dock (the user, 2026-12-03): one added does not show (only a launcher added shows), and a separator cannot be moved. The code says both work since 57a6a48 (2026-11-04: as many as wanted, anywhere, dragged like a launcher), and the think runs a dock built after it (f5e1603), so it is a bug: reproduce it on the think first (edit mode, right click, "Add separator", then drag it).
- [ ] Memory (measured 2026-10-19 on sway: 146 MB PSS, 122 MB of it cairo; the panel 52 MB): suspected the ~50 theme icons. Measure over a few days of real use with `heaptrack` (or DHAT) and `smem` to find the cache or callback holding it: icons or textures kept, widgets recreated on window or monitor events, a cache with no limit (review 2026-11-23).

## 6. Apps

| App | Effort | Status | Notes |
|---|---|---|---|
| orbit-calc | low–medium | Done | |
| orbit-clip | low–medium | Done (alpha) | Small UI; Wayland clipboard protocol and sync with XWayland |
| orbit-view | medium | Done (alpha) | Image viewer: decode, zoom, browse the folder |
| orbit-play | medium–high | Done (alpha) | GStreamer, many formats |
| orbit-blink | low–medium | Done (alpha) | Screenshots: full screen, current window, rectangle |
| orbit-read | medium | Done (alpha) | TXT and MD are simple; PDF needs a rendering library |
| orbit-files | high | Done (alpha) | A file manager has many edge cases (Yazi as reference) |
| orbit-edit | high | Done (alpha) | A real text editor |
| orbit-aigent | high | Working (alpha) | Voice layer for talking to coding agents (Claude Code, Codex CLI, Gemini CLI, OpenCode, Kimi Code): Whisper + Piper, latency; ships together with its panel widget (§13) |

Also done since: orbit-settings, orbit-term, orbit-safe, orbit-run,
orbit-pathfinder, orbit-wallpaper; the station pair is in §9.

- [ ] Orbit-Calc failed once with "Exec format error" from
  `/run/user/1000/orbit-bin/orbit-calc` (the user, 2026-12-03). On the think
  the binary and the link are fine (x86-64, 0.1.0+git…f5e1603), and the
  links were made again at 19:12 that day: find on which machine it
  happened; a binary caught half-written by an upgrade is the likely cause,
  in which case `10-path.sh` could link only complete ELF files.
- [x] (2026-12-03, ccdddb5: the core floats it at its own size unless a rule of the user's says otherwise) Orbit-Blink opens tiled and takes space on the desktop (the user,
  2026-12-03): it should float by itself, at its own size (an xdg-dialog
  hint or a default `rules:` entry in the core for its app_id).

## 7. Orbit Linux (`orbit-linux.txt`, plan in `docs/PLANO-DISTRO.md`)

Decided on 2026-10-21: prebuilt `.deb` packages (nothing compiled at install),
own installer (Rust + GTK4, running in orbit-core), EFISTUB as UKI with the
`BOOTX64.EFI` fallback, offline ISO, Plymouth handing over to orbit-greet.
**An existing `/home` is never formatted.**

- [x] Phase A: `distro/ci/build.sh` builds the debs in a Debian 13 container (`docker run debian:trixie`, 28 packages, 2026-10-23). It ran in GitHub Actions until 2026-11-21; GitHub now keeps only the code. Publishing stays at home.
- [ ] One command at home for the whole release (review 2026-11-23: keeping the apt repository and the ISO by hand eats quiet hours): build the debs, build the ISO, boot it in a VM as a smoke test, publish to the repository, so a release costs no attention.
- [x] Phase A: the hp on the packages instead of `install.sh` (the think is, since 2026-10-23): orbit-desktop, orbit-remote-server, orbit-local-station, orbit-aigent and ArtCraft's 14 from the local repository, LibreOffice purged, `/usr/local/bin/orbit-*` and `~/.local/bin/orbit-*` removed (2026-10-24). To verify after a reboot.
- [x] The keyring prompter's D-Bus service in `orbit-prompter` (`/usr/share/dbus-1/services/`), gcr's file of the same name set aside by `dpkg-divert`; no copy by hand in the home any more (2026-10-24).
- [x] Packaging: `orbit-notify` says `Provides: notification-daemon` and `orbit-polkit` `Provides: polkit-1-auth-agent`, so dunst and the other polkit agents can go without taking blueman and network-manager-applet along (2026-10-23).
- [x] The hp's `~/.local/bin/orbit-*` (its own builds, synced by Syncthing) came before the packages' `/usr/bin` on the think: off the hp, `~/.shell/10-path.sh` puts links to `/usr/bin/orbit-*` in `$XDG_RUNTIME_DIR/orbit-bin` ahead of the PATH (2026-10-23).
- [x] Phase A: `orbit-defaults` (default applications by MIME type, the GSettings override, the examples), pulled by `orbit-desktop`; `orbit-common-data` not needed, its files are compiled in (2026-10-23).
- [x] Phase A: `orbit-fonts`, CaskaydiaCove Nerd Font (the panel's) from the Nerd Fonts release, its own version (3.5.1-1), the same file every build; pulled by `orbit-desktop` (2026-10-23).
- [x] Phase A: `orbit-ruffle`, Ruffle's own nightly (the one the hp runs, 2026-10-20), pinned and checked, the same file every build; `orbit-play` suggests it (2026-10-23).
- [ ] Phase B: `orbit-studio` with ArtCraft mirrored; Orbit egui theme. Done when a fresh Debian 13 VM becomes this desktop with `apt install orbit-desktop orbit-studio`. Its packages resolve: a clean `debian:trixie` container with the local repository plans 1155 packages, every Orbit and ArtCraft one among them (2026-10-23); the VM itself and the egui theme still to do.
- [ ] Phase C (after core Phase 2): `orbit-install` and the ISO — disk, hostname, user, password; "will format X / will keep Y" confirmation; existing `/home` reused with the owner's UID — a partition holding user data that is clearly the `/home` mount (partition, LVM, LUKS, btrfs `@home`) is kept as it is, never formatted; a single partition with `/` and `/home` together has everything but `/home` deleted and the install goes on in that same partition; "wipe everything and start from scratch" is always offered as an alternative; progress and log on screen; automated install test in a Proxmox VM.
- [ ] systemd-boot does not count boot tries on the think (found with
  Settings B7, 2026-11-15): the UKIs keep their `+3`, and `systemd-bless-boot
  status` says "Couldn't determine boot state", so PLANO-DISTRO §6.3's
  fallback to the older kernel does not work.
- [ ] Phase D: site, docs, stable/testing channels, security policy, arm64 image, check the "Orbit Linux" name.
- [ ] Packages without an official `.deb` (Popsicle, Ghostty, AniCraft, craft-fonts): AppImage managed by Orbit, or own package.
- [x] Update `docs/PLANO-DISTRO.md` §9: the "orbit-greet doesn't exist yet" risk is gone (2026-10-22).

## 8. Orbit-Safe (`orbit-safe.txt`)

A place to keep passwords safely, reachable after authenticating. It is the
`orbit-keys` app of core Phase 5 (Secret Service, over gnome-keyring today).

- [x] Fold `orbit-safe` and `orbit-keys` into one app and one name: `orbit-safe` (2026-10-24). The keyring's items (all collections but the session's), search, copy (marked as a secret, wiped after 30 s), edit, new, delete, a password generator.
- [x] MFA, stored and shown: TOTP codes (RFC 6238, checked against its vectors), from a base32 key or an `otpauth://` link, items of the safe's own schema in the keyring.
- [x] Opening by PAM (`/etc/pam.d/orbit-safe`), each module's question shown on the card: the password today; a code from the phone (`pam_google_authenticator`) is a line in that file. Closes after 5 min unused, with the session's lock and with Esc.
- [ ] Biometrics to open it: the card already shows what pam_fprintd and howdy say; to be tried once fprintd/the face are set up (§3).
- [ ] Test the open window on screen (list, codes, edit, new, delete): the keyring calls are tested (`cargo test -p orbit-safe -- --ignored`), the window only up to the password card.
- [ ] Reading a QR code from the screen or a picture (today the `otpauth://` link is pasted).

## 9. Remote edition: `orbit-local-station` + `orbit-remote-server` (`orbit-station.txt`)

A pair that works only together (LTSP-like), replacing the old Orbit-Station
and `orbit-remote` names:

- `orbit-remote-server`: a sharing layer of orbit-core, not a second Orbit.
  It runs as a separate process, a privileged client of the core (as the
  greet is), over a private protocol: the core hands it the frames (dmabuf,
  no copy) and takes the remote input back (libei). The session is the
  same one, GTK4 apps and all; it can be installed, turned on and off on
  its own, and a crash in it leaves the local session running.
- `orbit-local-station`: no local interface of its own; it pulls the greeter,
  and then the whole session, straight from `orbit-remote-server`.

Decided on 2026-10-22:

- **Rust + Slint** for the server's own small interface (pairing by QR or
  token, who is connected, on/off, quality) and for every client: the web
  page (WASM), `orbit-local-station` (Slint's LinuxKMS backend draws straight
  on the screen, no compositor) and, much later, Android and iOS. The
  desktop apps stay GTK4: what travels is the session, not the interface.
- **What the remote sees:** first a mirror of the screens (it proves the
  whole chain), then a virtual output at the client's own resolution in the
  same session, the local screens locked meanwhile. A separate session per
  station only when there are several.
- **Media:** GStreamer (`webrtcbin`, VA-API encoders, Opus), the control in
  Rust. Video H.264/HEVC/AV1 in low-latency mode over WebRTC (UDP; WebSocket
  only for signalling); decoded on the client's GPU (WebCodecs in the
  browser; VA-API, MediaCodec or VideoToolbox natively). Audio Opus both
  ways; keyboard on a reliable data channel, the mouse on an unreliable one;
  gamepads as a virtual device (uinput); microphone and webcam up to the
  server as PipeWire virtual nodes.

The think and the Julas VM are set aside for now: they are the test machines
for this pair.

**Status (2026-10-23, paused):** phase 1 working end to end on the Julas
VM, the browser on the hp as the client: the VM runs the whole Orbit stack
from the apt repo (b61d73e) on its RTX 3050 at 1920×1080@60; a browser
pairs with the code shown on its screen, gets the screen over WebRTC
(NVENC) and drives it with its mouse and keys. Not measured yet: the
latency. The day by day is in `docs/WORKLOG.md`.

Done:

- [x] Started 2026-10-23. Decided then: the phase-1 web client is a small HTML/JS page served by the server (Slint stays for `orbit-local-station`, the server's own interface and the phones); the ≤ 20 ms mark is for the native client, the browser's latency measured and noted; the first client is a browser (the hp's, in the end). Capture through wlr-screencopy with damage into a dmabuf first (works on sway too), the private protocol later.
- [x] Core: screencopy with damage (`copy_with_damage` waits for a change), `outputs` mode in `core.yaml`, the GPU chosen by its render node in sysfs (not QEMU's VGA), wlr-virtual-pointer and virtual-keyboard taken as real devices (2026-10-23).
- [x] Capture into GBM dmabufs on the render node, four in turn; linear by the flag, else the linear modifier (NVIDIA), else the driver's layout (2026-10-23).
- [x] Encoding on the GPU, the dmabuf as it is: VA-API (`vapostproc → vah264enc`) or NVENC (`glupload → glcolorconvert → nvh264enc`), CBR 20 Mbit/s, no B-frames. Measured: hp VA-API 7 ms (nested), VM NVENC 58 fps at 1080p, 5.0 ms median, 5.6 ms at 95% from the copy to H.264 (2026-10-23).
- [x] Serving: port 7311, the page and its WebSocket (pairing, signalling), a six-digit code by notification (five wrong ones make a new one), one client, `webrtcbin` with zero-latency RTP; the page asks the browser for no buffering and shows fps, buffer and decode times (2026-10-23).
- [x] Remote mouse and keys: the page sends moves as fractions of the picture, buttons, the wheel and keys by place (`KeyboardEvent.code`); the server's virtual pointer is over the shared monitor, its keyboard uses the seat's keymap; full screen holds the keyboard (Chrome's Keyboard Lock). Tested from the hp: works (b61d73e).
- [x] `orbit-local-station` started (2026-10-23): the screen and keyboard straight from a text console through Smithay's backend (libseat, DRM, libinput; no compositor), its own screens in Slint's software renderer (Slint's LinuxKMS backend hands over keys only as text, the server wants them by place). Pairs once by the code; the server hands back a token (it keeps only the SHA-256, `~/.local/state/orbit/remote-tokens`; the station keeps it with the server's address). The server's address typed on the screen when none is set (`~/.config/orbit/station.yaml`, over `/etc/orbit/station.yaml`), F2 for another; Ctrl+Alt+Backspace quits. Tested on the hp against its own server: pairing, token, reconnecting (b386573).
- [x] The greet chooses Local or Remote, as a display manager chooses a desktop (2026-10-23): Remote has Orbit-Login check the same password (`station` request) and open a second session of the user on a free console running `orbit-local-station`; the local session stays locked on tty1 and comes back when the station quits. Shown only with Orbit-Login and the station installed.
- [x] `orbit-local-station` shows the session (2026-10-23): webrtcbin, VA-API decoding into a dmabuf put on the screen as it is, the picture fitted whole; the keys (evdev codes) and the mouse go to the server, Ctrl+Alt+Backspace and Ctrl+Alt+F1…F12 kept locally; leaving the session on the server (`ended`) quits the station. Tested on the hp: works.
- [x] Server: keys also by their evdev code (the station's); view only when the compositor has no virtual pointer, instead of dropping the client.
- [x] Julas VM as the server: sway, rofi and Sunshine removed, Orbit and its metapackages from the repo, its own home on its disk (data folders linked to `/mnt/jas`), session open at boot (`/etc/orbit/login.yaml`, backup `.antes-remoto`), packages `orbit-login`, `orbit-prompter`, `orbit-remote-server` added to the build (2026-10-23).

Pending:

- [ ] Phase 1 **done when** the latency, a clock on the server's screen photographed beside the client's, is **≤ 20 ms on the LAN** at 60 fps (for the native client; the browser's noted). Note the page's stats too.
- [x] The server started with the session: on the Julas VM a `startup:` line in `~/.config/orbit/core.yaml` (hostname-guarded, behind the lock, log `~/.local/state/orbit/remote.log`). Packaged since 2026-10-24: `orbit-session` starts it when `~/.config/orbit/remote.yaml` (else `/etc/orbit/remote.yaml`, shipped off) says `start: true`, `virtual: true` for `serve --virtual`; left running on a session restart. The Julas VM's line moved there (2026-10-24, its `remote.yaml` says `start: true`; verified at a boot: the server from /usr/bin listening on 7311, the session unlocked).
- [x] The virtual pointer and keyboard only for orbit-remote-server: the core gives the two globals to a client whose program (`/proc/PID/exe`) is it, other clients do not see them (2026-10-23, nested-tested).
- [x] Pairing only while the session is unlocked: the server follows orbit-core's `lock` event; a code given while locked is answered `locked` (the page and the station say so), and the code is shown only once the session is unlocked. A remembered station still comes in, to the lock screen (2026-10-23, nested-tested).
- [ ] The remote greeter: a station reaching a server with no session open (who logs in, from the station). Now part of the plan for several sessions on one server.
- [ ] Several sessions on one server: N stations, N people, each their own session (a headless orbit-core per person, a broker on 7311 with the remote greeter, seatless logind sessions). Today one client at a time. Plan and phases: `docs/PLANO-MULTISESSION.md` (2026-12-03). Begun 2026-12-03 (c83a966): `orbit-core --headless[=NODE] --output WxH@R` runs with no screen, drawing only into screencopy (phase 0); the server encodes in software with x264 when there is no VA-API or NVENC (phase 1).
- [x] Input over WebRTC data channels (2026-10-27): the server makes two in the offer, `input` (reliable, in order: keys, buttons with where they were pressed, the wheel, a pad's buttons) and `motion` (unordered, no retransmits: the mouse's moves, the pads' axes); a position comes with its number (`seq`, a count per pointer and pad) and the server drops one older than the last; still for 50 ms, the last position goes again on `input`. The input has its own thread on the server, blocked on its inbox (no 20 ms read tick before it). `ping`/`pong` on `motion` measures the round trip (the station logs it, the page shows the connection's rtt). The WebSocket still takes input until the channels open. Tested nested with a station-like client (gi webrtcbin): 15 of 15 runs open both in 0.25 s, 10 of 10 pings back, 0.4–0.6 ms on loopback; the station and the page themselves not yet.
- [ ] **Latency at the level of VMware Blast Extreme and Citrix HDX (the user, 2026-10-27): as close to a direct USB cable as can be, on the LAN first and over the internet later, with no lag, delays or blinks.** In order:
  1. Measure before tuning: glass to glass (the clock photographed, above), and per step in the logs (capture → encode → network → decode → screen); the station's rtt log and the page's.
  2. Video without key-frame spikes ("blinks"): intra refresh instead of a whole key frame every 2 s, a key frame only when asked (PLI/FIR); VBV of about one frame.
  3. Losses on the internet: NACK/RTX (`do-nack` on the transceiver) for one lost packet, FEC (ULPFEC/RED) when the rtt makes a resend too late; the station's jitter buffer sized from the measured jitter, not 0.
  4. Bandwidth that adapts: a congestion controller (TWCC feedback, GCC as gst-plugins-rs' `rtpgccbwe`, not in Debian's packages: build it, or our own on RTCP's loss/rtt) setting the encoder's bitrate and resolution as Blast's and HDX's adaptive transports do.
  5. Reaching it from outside: TLS for the page and its WebSocket (wss), STUN/TURN (ICE over TCP/443 as the last resort), the pairing and tokens kept, nothing open but one port.
  6. Text sharp at low bitrate: H.264 4:4:4 or HEVC/AV1 where both ends can, as both products do for text.
  7. Input in binary rather than JSON on the channels if the measurements show it counts (unlikely: microseconds).
- [x] Audio (Opus) to the client: the default output's monitor (`pulsesrc`, PipeWire's PulseAudio server), 10 ms frames, in the same WebRTC connection; the page plays it with the video (muted until a click if the browser insists), the station on its default output (`pulsesink`). Tested nested with a WebRTC test client: both tracks decoded (2026-10-23). Not tried yet: the station and the browser for real.
- [ ] Sound with the server and the station on the same machine (the hp against itself) comes back through the monitor: an echo. And the server's own speakers keep playing while a client listens (with phase 2, mute them).
- [x] Ctrl+Alt+Backspace and Ctrl+Alt+F1…F12 from a remote keyboard are held back by the core: they neither end the session nor switch the server's console (2026-10-23, nested-tested).
- [x] Phase 2, its base: virtual monitors in orbit-core (`output NAME create 1920x1080@60`, `output NAME remove`; a timer at the mode's rate stands in for the vblank), placed to the right of the local ones and last in the areas, so no local monitor moves. `orbit-remote-server serve --virtual` makes `REMOTE-1` at the size the client gives when it pairs (the station its monitor's, the page the screen's in device pixels) and removes it when the client leaves; plain `serve` mirrors as before (2026-10-23, nested-tested end to end).
- [ ] Phase 2, to decide together: `--virtual` as the default; what the remote sees there (today an empty area: the panel and dock show only on their `monitor:`, windows stay where they are); the local screens locked while a client uses it (a lock of the local monitors only, the virtual one and the remote input left working).
- [ ] Several monitors, only when the station has two or more (the hp has two): the server gives the session as many screens (phase 2's virtual outputs, one stream each), the station shows each on its own monitor, the pointer crossing between them as locally. With one monitor everything stays as it is. Chosen by the user over a mirror on both or the external only (2026-10-27): today the station shows the first connected monitor (the hp's eDP-1) and the external stays dark.
- [x] Mod+Left on the station went to a text console (2026-10-27, d78583b): the station took the seat only after its session was shown, so a getty got the VT and its reset turned the console's keyboard on, where Super is Alt and Alt+Left is Decr_Console. It now takes the seat first, as orbit-core. To verify on the hp's console.
- [x] The server tiled as an empty window on the Julas VM (2026-10-27, bffd0c3): NVENC's GL steps had GStreamer make a Wayland window; now a surfaceless EGL context (verified there with `encode`). The server also quits when orbit-core's socket goes, for orbit-session to start it on the next session.
- [ ] Phase 3: gamepads, microphone and webcam.
  - Gamepads and joysticks (2026-10-27): the station reads its own from evdev (libinput leaves them out; any `/dev/input/event*` with BTN_JOYSTICK…BTN_THUMBR and axes, looked for again every 2 s) and describes each to the server (`pad`: name, USB ids, buttons, axes with their ranges), then sends its events a report at a time (`pad-input`; after a SYN_DROPPED, the whole state), `pad-gone` when unplugged. The server makes each a uinput device with the same ids (SDL and Steam know the controller), destroyed with the client. The page sends the Gamepad API's standard pads as Xbox 360 controllers. The package brings `/usr/lib/udev/rules.d/71-orbit-remote-uinput.rules` (`/dev/uinput` to the seat's user, `uaccess`) and loads `uinput` (modules-load.d, and its postinst). Rumble (force feedback, back to the station) not yet. Verified on the hp (2026-10-27, 9bdffd2 from the repo): the postinst gave `/dev/uinput` to the user without a reboot, and a loop of the two sides' code (the server's making an Xbox 360 pad, the station's finding it in /dev/input, reading back a button, a stick and a trigger, then its removal) passed without root. To try: a real pad on a station, in a game.
  - Microphone, begun on branch `wip/station-mic` (2026-10-23): the server side works (a `pw-loopback` whose source is "Orbit Remote microphone", recorded from like any other; `pipewiresink mode=provide` makes a source that gives nothing), the station sends its default microphone. What stops it: the station's `webrtcbin`, as the answerer, leaves the microphone's transceiver unassociated (kind unknown) and answers the sound's line recvonly; a pad asked as `sink_1` before the offer trips an assertion in webrtcbin; a third, recvonly line on the server comes first in the offer. To try: the station asking for its line once the offer is set (`sink_N` of the server's microphone line, with that line kept last), or the station making the offer for its own line.
- [ ] The station's USB and Bluetooth devices in the session. Decided 2026-10-27: both. Recreated on the server for gamepads and headsets (the common case, low delay, works for Bluetooth and the browser too): gamepads done above; headsets = the sound already going + the microphone (`wip/station-mic`, next). USB/IP for any other USB device (drives, printers…), as a choice on top.
- [ ] PXE boot: a station machine boots from the network, with nothing installed, straight into the greet pointing at its orbit-remote-server (DHCP/TFTP or iPXE over HTTP, a small kernel and initramfs with the greet and `orbit-local-station`, the server's address given by the boot).
  - Begun 2026-10-24 with LTSP on the Julas VM (`distro/ltsp/build-station-image.sh`): a minimal Debian 13 chroot (`/srv/ltsp/orbit-station`, 516 MB squashfs) with `orbit-local-station`, a `station` user logged in on tty1 straight into it, `server:` the Julas VM; dnsmasq as a proxyDHCP only (the LAN's DHCP untouched), iPXE, NFS. **The think booted it and showed the Julas VM's session (2026-10-24, 4fb5a16).** On the way: dnsmasq 2.91 looped for ever on a UEFI client's port-4011 request when the proxy range carried a tag (the range and pxe-service lines go untagged); LTSP's pwmerge dropped the image's `station` user (`PWMERGE_SUR`/`PWMERGE_DUR`); the image needs the `ltsp` package (its initramfs hook lays the tmpfs over the read-only root; without it logind could not start); the iPXE menu needs `DEFAULT_IMAGE`; with two GPUs (the think: Intel first, the monitor on the AMD) VA-API must be the monitor GPU's (`varenderD129…`). `STATION_SSH_KEY` adds SSH to the image to look into a station.
  - [ ] At boot the station's first start can fail to take the GPU (logind's TakeDevice, libseat's stale EAGAIN): the profile's retry 30 s later works. To do: retry inside the station instead.
  - [ ] Turning the station off: everything on its screen is the server's session, so its power menu turned the Julas VM off when the user meant the think (2026-10-24). Today only the think's power button (logind) or Ctrl+Alt+Backspace. To decide: a station key of its own (not sent to the server) with "power off / restart this station", and/or the session's power-off asking "the server or this station?" while a station shows it.
  - Later: the token lives in RAM, a reboot pairs again; the greet in front instead of the station alone.
  - The station decodes on any machine (2026-10-24, 687f8f0, 9320450): `decoder:` in station.yaml, `auto` taking VA-API, then V4L2 (a Raspberry Pi's `v4l2h264dec`, converted by `v4l2convert`, the Pi's ISP), then software (`avdec_h264`); a picture in memory is scaled by the screen as it draws (on the hp: 1080p decoded in 2.7 ms, converted in 3.3; the CPU's scaling would add 4). Not tried on a real station yet.
  - Raspberry Pi 4 (2026-10-24): orbit-local-station for arm64 (`build-debs.sh --arm64`, cross-compiled in Docker; the repository publishes orbit and orbit-public for arm64 too), `distro/ltsp/build-station-image-rpi.sh` on the Julas VM: Raspberry Pi OS Lite arm64 (its kernel has the H.264 decoder) in `/srv/ltsp/orbit-station-rpi`, the root over NFS with no initramfs, LTSP's init, cloud-init off, the Pi's boot files at the TFTP root. Not booted yet: the Pi needs the network in its EEPROM's boot order and a cable.
- [ ] Later: Android and iOS clients (check Slint's iOS support then).
- [ ] External drive on the client (TV, FireStick, Android, iOS) visible to the session; the user's whole environment possibly living on it.
- [ ] Goal: replace Sunshine + Moonlight (they ran on the Julas VM, gone
  since 2026-11-15; the latency above now needs the hp or the think as the
  server).
- [ ] Orbit Remote Server's own page in Orbit-Settings (the user,
  2026-12-03): today it is only a row on the Services page. Its settings
  there, and among them streaming one program instead of the whole session:
  e.g. only Steam offered to the remote login or a network-booted station,
  the client seeing and driving that program alone.

## 10. Open decisions

- [x] `orbit-remote-server`: Slint, for the clients and its own small interface (2026-10-22, §9).

## 11. Orbit-Edit
- [x] Two look-alike search buttons in the toolbar: quick open (Ctrl+P) now has its own icon (`go-jump-symbolic`).

## 12. Orbit-Files
- [x] Multiple selection: boxes, Shift+click and Shift+arrows for a range, Ctrl+click and Ctrl+Space for one, Ctrl+A, Ctrl+I; and the function keys F1–F12 (2026-10-22).
- [x] A click on empty space clears the selection (2026-11-03).
- [x] What the other file managers have and Files lacked (the user's pick, 2026-11-03): Ctrl+Z (move, rename, copy, trash, new file or folder; `undo.rs`); search in the subfolders, by name or by the text inside (the filter bar's "Subfolders" and "Contents", Ctrl+Shift+F); New document from ~/Templates (or empty); Computer as a page of disk cards with their free space; zoom with Ctrl+wheel or Ctrl+= − 0; the list's columns chosen by right-clicking the headers (permissions, owner, group, folder), and "Sort by" in the menu for every view; Open as administrator (GVfs admin://, polkit). Columns and zoom kept in `files.yaml`. Seen on a virtual output: the list's columns, the zoom, Computer, both searches.
  - [ ] Not tried by hand yet: Ctrl+Z, the menus (templates, sorting, columns, administrator), Ctrl+wheel.
  - Left out on purpose (the user, 2026-11-03): restoring the last session, and the view remembered for each folder.
- [x] A new icon: the drawing in today's cannot be made out (the user, 2026-12-03; a plain folder with the orange moon, ccdddb5).
- [x] (2026-12-03, ccdddb5; not tried by hand) A right-click menu on every place of the sidebar, not only the bookmarks (which have up, down, remove): the Trash with "Empty trash", and the basic actions for the others (open in a new tab, properties, unmount for a drive…) (the user, 2026-12-03).
- [x] The list's name column keeps a minimum width (the user, 2026-12-03; 24 characters, ccdddb5).

## 13. Orbit-Aigent

A voice layer for coding agents, after Jarvis (github.com/adewaskar/jarvis):
the daemon `orbit-aigent` and the panel's `aigent` module, Full (4 × 3) and
Mini (2 × 1). A sphere whose edge moves as a spectrum, with a spectrum
across it: white waiting, red listening, yellow speaking, the colour
sweeping in from the edge. Decided on 2026-10-22: a wake word (the
microphone always open), Portuguese and English detected by themselves,
and anything that changes something confirmed by a spoken "yes" or a click.
The day by day is in `docs/WORKLOG.md`.

**Status (2026-10-23):** working end to end on the hp with Claude Code, by
the user's voice: "Jarvis, …" → Whisper on the iGPU → `claude -p` → Piper,
with spoken confirmation of changes and interruption by the name. Started
by `orbit-session`. Not tried yet: speakers (echo cancelling set up, tried
only with the headset), the lock (needs a login with the new core), the
other three agents (not installed).

Done:

- [x] Daemon: microphone, voice detection, states, socket; `orbit-aigent demo` (2026-10-22).
- [x] Panel module: the sphere in both sizes, clicks, the agents' menu, yes/no while it asks (2026-10-22).
- [x] Whisper (whisper.cpp in the daemon): the wake word loosely matched ("Javis", "Já viz"), pt and en with Portuguese on a near tie, the name cut off a request said in one breath, a request said while the name was being heard kept (2026-10-22).
- [x] Whisper on the iGPU (Vulkan, the `vulkan` feature, built by `install.sh` when `glslc` is there): small finds the wake word in 0.4 s, large-v3-turbo hears the request in about 2 s; hints for short requests and for yes/no answers (2026-10-22/23).
- [x] Claude Code headless (`claude -p`, stream-json), the session resumed between requests, told its answer is spoken and that the desktop is Orbit; reading tools and look-only commands free (2026-10-22/23).
- [x] Piper: the answer said sentence by sentence in the request's language (`pw-play`), the sphere moving with the voice (2026-10-22).
- [x] Confirmation: `--permission-prompt-tool` → `orbit-aigent approve` (MCP) → the daemon asks aloud ("Posso abrir o kitty?"), an answer said over the question counts, a yes holds for the rest of the request; spoken yes/no or a click (2026-10-23).
- [x] Interrupting it while it speaks: "Jarvis, para" silences it, anything else after the name is a new request (2026-10-23).
- [x] Started by `orbit-session` (left running on a restart), its log in `~/.local/state/orbit/aigent.log`; deaf while the session is locked (2026-10-23).
- [x] Its own voice through speakers taken out: PipeWire's echo canceller as `orbit-aigent-mic` (`data/pipewire/60-orbit-aigent-aec.conf`), and speech that is mostly its own words ignored (2026-10-23).
- [x] Core, for it: `move … to output`, and the lock state sent on subscribing (2026-10-23).
- [x] Mod+A to start listening and to cancel, with the chime (verified on the hp 2026-10-24).
- [x] Turned off and on from the sphere's right-click menu (last item) or `orbit-aigent off|on`: the microphone closed, the sphere dim, kept across restarts in `~/.local/state/orbit/aigent-off` (2026-10-26).

Pending:

- [ ] Try with speakers: no self-interruption, "Jarvis, para" and confirmations through the echo canceller.
- [ ] Try the lock after a login with the new core (log: "the session is locked: deaf").
- [ ] Codex CLI (OpenAI, on the list since 2026-10-27, not installed on the hp), Gemini CLI, OpenCode and Kimi Code: their headless modes and how each asks for permission. Kimi Code is on the hp (`~/.kimi-code/bin`, found there since the installer only adds it to `~/.bashrc`); OpenCode not yet.
- [x] A short sound when woken: two rising notes through `pw-play` as its voice (the echo canceller takes them out), `chime: false` in `aigent.yaml` for none (2026-10-23). Not heard yet.
- [x] A shortcut: Mod+A, `exec orbit-aigent toggle` (listen, or cancel), among the core's defaults (2026-10-23).
- [x] Packaging: the PipeWire file, in `/usr/share/pipewire/pipewire.conf.d/`, and pw-play and the echo canceller recommended (2026-10-23).
- [ ] Packaging: the `vulkan` feature, Piper and its voices, the models (about 800 MB).
- [x] The local voice (2026-10-27, `voice.rs`): Gemma 3 4B in llama.cpp's `llama-server`, started by the daemon (a free port, ended with it) when `voice:` is in `aigent.yaml`. Each request is sorted first (its own question, one word forced by a grammar, examples as turns): a task goes to the agent, announced at once ("Certo, vou pedir ao Claude."); conversation is answered by the voice, said sentence by sentence as it is written, in Whisper's language, with the date and time in the turn. The agent's answer is said as the agent wrote it (the user chose this over the voice summing it up, which changed numbers: "861 MB livres em 100 GB" for "92 GB, 100% em uso", and took 2–6 s more on the hp) and kept in the voice's conversation ("repete" works). Measured on 52 of the user's requests: Julas (3050) 44/52, the hp (Vega 8) 43/52, every error a conversation sent to the agent; the route in 0.12 s / 0.5 s, the first sentence 0.3–0.5 s / ~1.2 s. Two slots and `--swa-full` (Gemma 3's sliding window keeps no reusable prefix otherwise). `orbit-aigent voice [--en] <request>` tries it alone. Verified end to end on the hp with requests played as the microphone (`ORBIT_AIGENT_INPUT`, Piper's voice): conversation, a task with Claude, and "repete".
  - [ ] llama.cpp packaged (not in Debian 13): today the hp points `voice.server` at the one inside Ollama (`/usr/local/lib/ollama/llama-server`, `GGML_BACKEND_PATH` to its Vulkan library); the Julas (CUDA) has none, so it runs without the voice. And the model (~2.5 GB, `models/gemma-3-4b-it-Q4_K_M.gguf`).
  - [ ] Gemma 4 in its place, also choosing the model for each task: the plan is §13b.
  - [ ] Gemma's weak spots: concepts and opinions often sent to the agent (slower, not wrong); its general knowledge is shaky (a made-up "curiosity"); a long first sentence delays the voice (cut at commas?).
- [ ] Speaking the agent's answer while it is still being written (stream-json), for a shorter wait.
- [x] The wait, counted (2027-01-01, `clock.rs`): from the end of the request to the first sound of the answer, in the middle of the sphere (Mini: whole seconds beside it); then the time it took stays by the agent's name and in the tooltip. The announcement does not stop it, and the wait for the user's yes is not counted. The log says where it went: "answered in 13.2 s (heard 9.8, agent 2.6, spoken 0.8)", the numbers §13b needs. Run on the think with a recorded request and a silent `pw-play`; not seen in the real panel yet, and the pause for a yes only tested alone.
- [x] The diagnostics taken out: the room level every 30 s and `ORBIT_AIGENT_DUMP` (2026-10-24).

### 13a. Voice-native Orbit (plan, 2026-11-23, to discuss)

The goal the user set: the user talks to the system and asks for things,
instead of keyboard and mouse. A review with Gemini (2026-11-23) picked the
voice layer as the one thing to lead Orbit's story with. Today the daemon
sorts a request into conversation (the local voice) or a task (a coding
agent, `claude -p`, which acts through shell commands): powerful, but slow
for "open the terminal", and a shell is the widest door there is. The plan
gives the system its own verbs, so most requests never need a coding agent.
Related, not merged: the long-term HAL/text-interface vision
(`.claude/planning.md`, 2026-11-02) — no `docs/HAL.md` without the user's OK.

**The design, in five parts:**

1. **`orbit-mcp`, the system's verbs.** One MCP server over what exists
   (the core's sway IPC, `orbitctl`, D-Bus: NetworkManager, PipeWire, logind,
   orbit-notify, MPRIS). Tools, each with a risk level (`read`,
   `reversible`, `destructive`):
   windows and workspaces (focus, move, close, layout, area), apps (open an
   app, a file, an address), files (search, open, move, trash; Files' undo
   journal behind it), settings (volume, brightness, Wi-Fi, Bluetooth,
   monitors, wallpaper, do not disturb), notifications (read, dismiss),
   media (play, pause, next), clipboard, capture (Blink), calculator,
   Pathfinder's services ("open WhatsApp", "read the unread",
   `PLANO-PATHFINDER.md`). MCP because every agent speaks it: the same
   tools serve the local voice and Claude, Codex, Gemini CLI.
2. **Three tiers, by cost.**
   - Tier 0, no model: a small grammar for the frequent short commands
     ("abre o terminal", "volume 30", "área 2", "para"), in under 300 ms.
   - Tier 1, the local model with tool calling over `orbit-mcp`: one-step
     desktop actions, private and around a second. Gemma 3 4B was measured
     for sorting only; a model trained for function calling (Qwen, Gemma's
     newer ones) to be measured on the user's requests.
   - Tier 2, the coding agent: many steps, open questions, code, system
     administration; it gets `orbit-mcp` too, so it stops reaching for the
     shell to move a window.
3. **What is on screen, as context.** MCP resources: the focused window and
   its app, the workspace tree (`get_tree`), the selection, the clipboard,
   recent files, notifications. Owning the apps is the advantage here: each
   Orbit app exports its own actions over D-Bus (Files: "the selected
   files"; Read: "the open PDF, page 12"; Play: "the video playing").
   Third-party apps later through AT-SPI; a screenshot read by a vision
   model only as the last resort.
4. **Safety.** Confirmation by risk level, through what exists (the spoken
   yes or a click): `read` free, `reversible` announced, `destructive`
   asked. A plan of several steps said and shown before it runs ("vou fazer
   três coisas: … posso?"). Text read from the screen, a page or a message
   is content, never an instruction (prompt injection). Every action in a
   journal, undone where possible. Deaf while locked (already).
5. **The conversation.** A caption on screen with what it heard and what it
   will do (errors are caught there, and trust is built there); questions
   when a request is ambiguous, with numbered choices ("qual dos dois
   PDFs?"); a follow-up window of a few seconds without the wake word;
   dictation into the focused field (`zwp_virtual_keyboard` or text-input);
   aliases and routines in `aigent.yaml` ("modo trabalho": these apps, this
   layout); the answer spoken while it is written (above). Keyboard and
   mouse stay complete: voice first, never voice only (noise, meetings,
   accessibility).

**Done 2026-12-20: `orbit-mcp`, the agent's eyes and hands** (README,
"Orbit-MCP"). The desktop as the Chrome extension gives a browser:
screenshots (wlr-screencopy, scaled to what the model reads whole), a
virtual pointer on each monitor and a virtual keyboard typing with the
active layout's keys, the windows through the IPC, applications by name,
the clipboard, and AT-SPI's tree read and acted on (`read_window`, `act`).
The guard is orbit-core's (`agent.rs`): an orange frame while it acts,
Mod+Shift+Escape (`agent toggle`) stops it and drops its input at once,
nothing while locked, no keys at password prompts (the list is
`orbit_ipc::agent`, shared with orbit-mcp, which also refuses those windows
and password fields over AT-SPI). Tested end to end in a headless core
(calculator by clicks, keys and AT-SPI actions; typing with characters off
the layout; two monitors; a stop halfway through typing; a fake pinentry).
On the 1.0 Live (DRM on virtio-gpu, PVE VM 121): orbit-mcp moved the
pointer, the frame ran round the screen, Mod+Shift+Escape removed it, refused
the next calls and sent its notice (after fafb1eb: orbit-core needs
libnotify-bin, the image had no notify-send). Not tested yet: Firefox and
Qt over AT-SPI, a session reached over SSH on the hp.
Open: GTK's AT-SPI positions leave its widgets' margins out (some pixels
off; `act` does not need them); the system verbs below (settings, media,
notifications) as tools of their own; the tiers' local model on top.

**Phases:**

- [ ] Phase 1: `orbit-mcp` with ~20 `read` and `reversible` tools over the
  existing IPC; Tier 0's grammar; Tier 1 with a tool-calling model; the
  caption. Measured with the harness of the 52 real requests (2026-10-27),
  grown with desktop requests. Done when 80% of everyday desktop requests
  are carried out locally in under 1.5 s.
- [ ] Phase 2: context as resources, questions on ambiguity, dictation,
  aliases and routines, the follow-up window.
- [ ] Phase 3: Orbit's own apps export their actions over D-Bus; AT-SPI for
  the others.
- [ ] Phase 4: many steps on its own with the plan said first, the journal
  and undo, `destructive` tools behind confirmation.
- [ ] Open: which tool-calling model fits the hp's Vega 8 and the 3050; the
  wake word vs a key held; whether Tier 0 is a grammar or examples for the
  local model; one daemon or `orbit-mcp` apart (apart lets other agents use
  it without the voice).

### 13b. Gemma 4 as the router: which model gets each request (plan, 2027-01-01)

From `docs/strategies-claude-verbosity.md` (the user's) and the user's
request: Gemma 4 takes Gemma 3's place, and besides telling conversation
from task it chooses the model that does the task. Today every task goes to
`claude -p` with whatever model `agents.claude.args` or Claude Code's
default gives, so "how much disk is free" costs the same as a refactoring.
This is the sorting part of 13a's tiers; nothing here is built yet.

**The routes (proposed; the names in `aigent.yaml`, not in the code):**

| Route | For | Goes to |
|---|---|---|
| `talk` | greetings, concepts, sums, the time, "repeat" | Gemma 4 itself |
| `desktop` | one step on the desktop | `orbit-mcp`, by Gemma 4's tool calls (13a, Phase 1); until then, `quick` |
| `quick` | look something up, a state, a short reading | Claude Haiku |
| `work` | everyday tasks, several steps; **any doubt** | Claude Sonnet |
| `deep` | code, debugging, architecture, system administration | Claude Opus |

**Rules:**

- A doubt goes up, never down: the error allowed is a dearer model, as
  today's only errors are conversations sent to the agent. Gemma 3's
  probabilities were no use as a confidence, so the doubt is in the prompt
  and the examples, not in a threshold.
- The user's word wins: "usa o Opus" in the request, or a route fixed from
  the sphere's menu.
- The route changes the model only. Permissions, the spoken yes and the
  read-only list stay the same for every model.
- A conversation with the agent keeps its model or goes up, not down:
  prompt caches belong to a model, so each change reads the resumed session
  anew. It may come down when a new session starts.
- No router (no server, a timeout, a bad answer): `work`.

**What is taken from the strategies document:**

- [ ] Schema first: **yes, for the router**. llama-server holds the output
  to a grammar or a JSON schema: one field, `route`, from the list above.
  The request itself goes on word for word, never rewritten by Gemma.
  **Not for the agent's spoken answer** for now: it is prose to be read
  aloud, and JSON gets in the way of saying it while it is written. The
  document's `status`/`action`/`parameters` fit `desktop`'s tool calls.
- [ ] Token budget: **yes**, by route. A stricter `SPOKEN` (no preamble, no
  repeating the request, the result first) and `--model` and `--effort` for
  each route. A hard cap on output only as a guard: it cuts the answer
  short, it does not make the model brief.
- [ ] Compression by the local model: **no, for the spoken answer**. Tried
  on 2026-10-27, it changed numbers in 5 of 8 runs and added 2–6 s on the
  hp; the user chose the agent's own words. Open only for long logs on
  their way *in*, and only if measured to keep every number and path.

**Steps:**

- [ ] 1. The server back. The think has no `llama-server` (seen 2027-01-01:
  `aigent.yaml`, in the shared home, points at Ollama's, which is not
  installed there), so its daemon runs without the voice and sends every
  request to Claude. Needs the llama.cpp package above, with Vulkan, in a
  version that runs Gemma 4.
- [ ] 2. Gemma 4 chosen by measure: E2B and E4B (Q4), against Gemma 3 4B, on
  each machine. Check: thinking off for the router; the prefix cache still
  reused, with and without `--swa-full`; memory; Vulkan (llama.cpp issues
  report full prompt re-reads and endless unused tokens with Gemma 4: see
  whether the packaged version still has them). The think's Radeon has 4 GB,
  and Unsloth gives about 5 GB for the 4-bit models: E4B may not fit whole
  there, so E2B, or part of it on the CPU.
- [ ] 3. The test set, in the repository this time (the 52 requests' scripts
  were in a scratch folder and are gone): at least 100 requests, pt and en,
  each with its route, none of them among the prompt's examples. Personal
  details taken out: the repository is public.
- [ ] 4. The sorting, two ways compared: one question with five answers, or
  today's task/conversation question and then the model for tasks only.
- [ ] 5. In the code: `Route` in `voice.rs` with the new routes; `routes:` in
  `aigent.yaml` (route → agent, model, effort); `agent.rs` passes them; the
  log says route, model, time and the tokens from Claude's `result`.
- [ ] 6. Going up: "não resolveu" or an error runs the request again one
  route above, said aloud first. Never by itself after something was
  changed.
- [ ] 7. The stricter `SPOKEN`, before and after: output tokens and time to
  the first word, on the same requests.

**Done when:** no task taken for conversation; no `deep` request sent to
`quick`; at least 85% on the exact route; the route in 0.6 s or less on the
hp (0.55 s today); and tokens and waiting lower than with everything on one
model, by the log. If Gemma 4 does not beat Gemma 3, Gemma 3 stays and
gets the new routes.

**Decided (the user, 2027-01-01):** `work` is Sonnet.

**To decide (the user):** whether the announcement names the model ("vou
pedir ao Opus"); whether `quick` may go to another agent (Codex, Gemini
CLI, Kimi) once those are driven.

## 14. Gaps against the common equivalents (survey 2026-11-03)

What the usual counterparts of each module have and Orbit lacks, from a
read of the code (by keyword: an item may exist under another name — check
before building it). ★ = first. Started by the user's pick: the wallpaper
and dialogs kept above their windows.

Core (sway, niri, KWin), besides phases 2–5 of §4:
- [x] ★ Wallpaper, as light as feh: an image (or a colour) drawn under everything, per output or for all, set in `core.yaml` (`wallpaper:`, `outputs.<name>.wallpaper`); the greet stands on the same one, blurred and dimmed, and the eyes close over it (`wallpaper.rs`, 2026-11-03). Seen nested: the picture, and the lock with the greet over it. The greeter's own core (encrypted /home shut) cannot read the user's: a system picture in `data/greeter/core.yaml`.
- [x] ★ A dialog stays above the window it belongs to and keeps the focus (the user, 2026-11-03): focusing any window of a program brings its dialogs over it, the newest over the older and modal ones over all (GTK 3 cannot say modal on Wayland: the opening order covers it); a dialog keeps the keyboard while the pointer crosses the program's other windows; a click on a window with a modal dialog gives the dialog the keyboard; xdg-dialog spoken (GTK 4's modal hint). Seen nested with a Bambu-like client (main, a big second dialog, a modal confirmation), Wayland and X: the installed core hid the confirmation under the big one, the new one keeps it on top. Not tried: the real Bambu Studio, and the pointer crossing (no pointer in the nested test).
- [x] ★ Night light: wlr-gamma-control (`gamma.rs`), one client per monitor, the ramp back to neutral when it goes; on the screen only (2026-11-08). Not tried with gammastep on the hp yet.
- [x] ★ xdg-activation: a window comes forward (from another area, or minimised) for a fresh token (2026-11-08).
- [x] foreign-toplevel: ext-foreign-toplevel-list (Smithay's) and wlr-foreign-toplevel-management (`toplevels.rs`: activate, close, minimise, maximize, fullscreen) for Waybar's taskbar, nwg-dock and the like (2026-11-08).
- [x] Tablets: the pen moves the pointer and its tip clicks (no pressure yet); touch screens touch (2026-11-08).
- [x] The rest of what the common compositors speak (2026-11-08, `protocols.rs`, all seen advertised nested): pointer-constraints and relative-pointer (games, Blender), keyboard-shortcuts-inhibit (VMs, remote desktops; Ctrl+Alt+Backspace and the consoles still work), pointer-gestures, ext-idle-notify (swayidle), text-input-v3 and input-method-v2 (fcitx5, ibus; candidate windows as popups), xdg-foreign (portal dialogs), presentation-time (fed from the DRM vblanks), single-pixel-buffer, content-type, alpha-modifier, security-context (a sandbox's clients see none of the privileged globals: clipboard history, screen copies, monitors, gamma, the windows' list).
- [x] Touchpads and mice (`devices.rs`): tap, natural scrolling (both on for touchpads by default), speed, acceleration profile, disable while typing, click and scroll methods, left-handed; applied when plugged in and on `reload` (2026-11-08). Not tried on the hp's touchpad yet.
- [x] Window rules (`rules:`, as sway's `for_window`): float, workspace, size, position on its monitor, fullscreen, maximized, not taking the keyboard, by app_id and title (2026-11-08, seen nested).
- [ ] Left out: drm-lease (VR), HDR and colour management, ext-image-copy-capture (screencasts go through wlr-screencopy), tablet pressure and tools.
- [x] Monitor settings in a window: resolution, refresh rate, scale and rotation in Orbit-Settings, set at once (`output NAME mode|scale|transform`, new in the core) and kept in core.yaml under `HOST/NAME` only when confirmed, back by themselves after 15 s (2026-11-03). Where each monitor sits stays the panel's monitors module's. Nested: the commands on a virtual monitor, the page drawn. Not tried: a mode change on a real monitor.
- [x] A right click on the bare wallpaper (or a background layer's) runs `desktop_menu` (default `orbit-settings menu`) with the click's place: a small menu there, Wallpaper… and Monitors… (2026-11-03). Seen nested (menu run by hand; no pointer in the nested test).
- [x] Video and animated wallpapers (2026-11-04): `wallpaper.video` in core.yaml, played by `orbit-wallpaper` (new crate: a background layer surface per monitor, GStreamer playbin into gtk4paintablesink, GL so VA-API frames stay on the GPU; silent, the sound never decoded; gapless loop; fit as `mode`). The core starts, changes and ends it and tells it `pause`/`play` on its standard input — paused while locked, under fullscreen windows and with the effects off (battery on `auto`); the input closed, it ends, so it never outlives the core; a player that ends by itself is not started again until the config is read. Orbit-Settings: "Show" → "A video". Seen nested: plays on a monitor made after it started, pauses and resumes, ends when taken out, a missing file falls back, an animated GIF plays. Not tried: VA-API decoding on the hp, the cost there.
- [x] Wallpaper effects drawn from colours, in motion, as GPU shaders (`effects.rs`, `wallpaper.effect`): aurora, ink, facets, fire (red and yellow; blue and white with those colours), water; 2–5 colours, speed, fps (30). Time stops (no frames) with the effects off or on battery (`effects: auto`), under a fullscreen window and while locked. Chosen in Orbit-Settings, "Show" (2026-11-04). Seen nested, two frames apart each. Not measured: the GPU cost on the hp (Vega 8).

Greet: the on-screen keyboard over the lock is done (Settings C4, §0). (Biometrics: §3.)

Orbit-Run (rofi, KRunner, Ulauncher): today only commands.
- [x] ★ The installed applications (desktop files), fuzzy matched (2026-12-03, a413150: name, generic name, keywords and executable; accents and case ignored; seen in a headless core).
- [ ] A calculator in the line (`=2+2`), files, emoji, a web search.

Panel (Waybar, Plasma):
- [x] ★ Media (MPRIS): what is playing, play/pause, next — Spotify, the browser, Orbit-Play (the buttons existed; 2026-12-03, 17355ec: their tooltips say the title, artist and player).
- [ ] Keep awake (an idle inhibitor, "caffeine").
- [ ] Updates waiting in apt.
- [ ] VPN and WireGuard in the network module (§0, Step 10).
- [ ] Microphone and camera in use.

Dock (Plank, Latte, macOS):
- [x] ★ A mark on launchers whose app is open, and a click that goes to its window instead of opening another (2026-12-03, f855218; the next window of the app when it has the focus; not tried by hand).
- [ ] Hiding by itself; window previews on hover; pinning an app that is open.

Notify (dunst, mako): replying inside the bubble (inline reply), a sound, rules per app (silent, timeout, position).

Orbit-Edit (VS Code, Kate, gedit): all done 2026-11-08 (b048996) — the file watched on disk and saved as root, LSP (rust-analyzer seen nested: the error counted and underlined), git marks (seen), Ctrl+Shift+F, palette, recent and reopen, line commands, split, Markdown preview, terminal, spelling (seen), words and snippets completed, .editorconfig, trim and final newline, format on save, autosave, print, the sidebar's menu.
- [ ] Not tried by hand yet: the keys (no way to type into the nested session here), the terminal, printing, renaming with a server.

Orbit-Term (Ghostty, Kitty): saved SSH hosts (Termius), optional.

Orbit-Read (Okular, Evince):
- [x] ★ Opening at the page left (2026-12-03, aeca48e: PDFs, kept in ~/.local/state/orbit/read/pages.json; seen in a headless core).
- [ ] Notes and highlights in PDFs; bookmarks.
- [ ] EPUB, DjVu, CBZ; two pages side by side.

Orbit-Play (mpv, VLC, Celluloid):
- [x] ★ MPRIS (2026-12-03, 552bc97: `org.mpris.MediaPlayer2.orbitplay`, tested with playerctl).
- [x] ★ Going on from where it stopped (2026-12-03, 552bc97: files of 5 minutes or more, not from their first or last half minute).
- [ ] Chapters, a frame captured, an A-B loop; check hardware decoding (VA-API) is used.

Orbit-View (Eye of GNOME, gThumb, Gwenview): crop and resize, set as wallpaper, print.

Orbit-Pathfinder (Wavebox, Ferdium, Firefox): done 2026-11-08 (d95d5bd) — Ctrl+F, print, history (seen written, mode 600) and bookmarks with the address bar's suggestions, Ctrl+K, reopen the closed tab, downloads list, reader mode (F9), focus mode, split, private window, spelling, translation when `translate:` is set; `webkit://gpu` opens (hardware acceleration seen on: DMABuf renderer, WebGL, accelerated canvas). Always-active services now load one after another after the one shown.
- [ ] Left out: spaces and tree tabs (another tab model), extensions (WebKitGTK has none), another engine (Gecko cannot be embedded; CEF/Chromium means rewriting the services' layer).
- [ ] To decide (review 2026-11-23, asked again 2026-12-03): the user finds browsing slow and asks about Firefox's or Chromium's engine. Before a new engine, measure what is ours: the generic EasyList CSS rules injected in every frame and the data on NFS (`.claude/pending.md` #118–#120). And the scope question: a full general browser drains time from what only Orbit has; Pathfinder could stay the services' sidebar (WhatsApp, Outlook…) with general browsing left to Firefox.

Orbit-Blink (Flameshot, Spectacle):
- [x] ★ Recording the screen as video (2026-12-03, 98e7ff4: `orbit-blink record [screen|window|area]`, Mod+Alt+R starts and stops; H.264/MP4, VP8/WebM without an H.264 encoder; no sound yet).
- [ ] Marks before saving (arrows, text, blur), OCR, a colour picker.

Orbit-Calc: currency conversion; the history of calculations shown.

Orbit-Safe (Seahorse, KeePassXC): SSH and GPG keys; filling passwords into Pathfinder. (QR codes: §8.)

Apps other desktops have and Orbit does not:
- [x] ★ Settings: Orbit-Settings, Phases A–C done 2026-11-15 (`docs/PLANO-SETTINGS.md`, the track in §0; what is left to try is there).
- [x] ★ A system monitor: processes, ending one, use per app (2026-12-03, 115db14: Orbit-Monitor, a new package; ending from the window not tried).
- [x] Updates in a window: Orbit-Settings' Updates page (B2). Printers and scanners: B4.
- [ ] Disks: partitioning and formatting (Popsicle only writes images; Settings' Storage page only shows the space).

## 15. Services in Orbit Linux (planned 2026-11-15)

Every network, media and storage service is a switch on Orbit-Settings'
"Services" page, on any install: switching it on installs, configures and
starts it; off stops it; remove uninstalls it, keeping its data. The
purpose `orbit-install` asks for (Desktop or Server, PLANO-DISTRO §6.6)
only decides which switches start on. No `orbit-server` metapackage, one
ISO. The plan, with the page, the packages
and the ports, is `docs/PLANO-DISTRO.md` §12. From Debian 13 (checked
2026-11-15: nftables 1.1.3, dnsmasq 2.91, unbound 1.26.2, wireguard-tools,
fail2ban 1.1.0, podman 5.4.2); the four applications run
in containers from their projects' official images.

Reviewed with the user, item by item (2026-11-15):

- [x] The model: one `orbit-<service>` package per service (the Debian or
  upstream package, Orbit's defaults, its firewall file), installed, started
  and configured by a small `orbit-services-helper` under pkexec and polkit
  that takes only typed, validated commands (apt-get rather than PackageKit,
  revised the same day).
- [x] One ISO. Its boot menu: *Orbit Live* (the essential, from the medium)
  and the advanced options, where the debian-installer stays until
  `orbit-install` covers every layout; no *Install Orbit* entry (revised
  2026-11-21: `orbit-install` is started from inside the Live, §0 Step 9).
  *Station* stays the network-booted thin client.
- [x] `orbit-install` (PLANO-DISTRO §6.6): one screen, in Rust and GTK in the
  Live's orbit-core, Calamares turned down. It detects the disks (type,
  size, contents, an existing `/home`), the network cards (which are
  connected, private, CGNAT or public address, and whether a DHCP server
  answered) and the GPU, and proposes: the system on the fastest disk, the
  other empty disks as storage (btrfs, RAID1 with two or more, in `/srv`);
  one card with a private address: desktop, or a home server with dnsmasq
  in Proxy mode; one with a public address: no DHCP, WireGuard as the hub;
  two cards, one public: the home's router (Network mode on the private
  one, NAT). One question, "Desktop / Server", preselected from what was
  found; a "Multimedia kit" box for servers (the four containers below). A
  disk with data is never formatted without an explicit choice.
- [x] Storage: Samba and NFS shares, disk health (smartmontools, warnings
  through orbit-notify) and Syncthing (1.29.5 in Debian, which the user
  already runs between machines; global discovery, relays and usage
  reports off by default). ZFS left out; snapshots of the data and
  backups (restic, borg) left out for now.
- [x] Phones: Android through Syncthing-Fork (the community fork; the
  official app was discontinued at the end of 2024), one folder per device
  on the server with Syncthing's versioning on. No specific work for iOS or
  Windows (the user, 2026-11-15): Möbius Sync and iPhone backups through
  libimobiledevice left out.
- [x] Immich (`orbit-immich`): photo backups from the Android app in the
  background, through the tunnel; its units made from a pinned release's
  `docker-compose.yml` (v3.4.1 on 2026-11-15).
- [x] A server may have no graphical session: `orbit-base` (the firewall,
  `orbit-services`, `orbitctl`) instead of `orbit-desktop`, a console
  login, SSH by key on the LAN and the tunnel only (`orbit-ssh`), run
  through `orbitctl services` or from a desktop's Orbit-Settings over SSH,
  which runs `orbitctl services --json` there: no new daemon listening.
- [x] Plain nftables on every install (`orbit-firewall`, pulled by
  `orbit-desktop`, on by default), chosen over firewalld and ufw. Only the
  `inet orbit` table is deleted and reloaded, never Debian's default
  `flush ruleset`. OpenSnitch optional, off the page.
- [x] dnsmasq (`orbit-dnsmasq`) in two modes: *Proxy* (the default: the
  router keeps DHCP; PXE's proxy DHCP and TFTP, no DNS) and *Network* (by
  choice: this machine's DHCP, names from the leases and reservations,
  answering only for `home.lan` on `127.0.0.1:5300`). IPv4 only for now;
  `bind-dynamic`, LAN and tunnel interfaces only.
- [x] Unbound (`orbit-unbound`) is the network's resolver on port 53 of the
  LAN and the tunnel: its own recursion by default (DNS-over-TLS an
  option), DNSSEC; `home.lan` forwarded to dnsmasq; RPZ blocklists
  optional. Without these services, names come from mDNS (Avahi).
- [x] Fail2Ban (`orbit-fail2ban`): `sshd`, and `orbit-remote` for wrong
  pairing codes when the remote server is on; banning in the Orbit table.
  CrowdSec off the page, documented as an option.
- [x] Navidrome (`orbit-navidrome`, music over the Subsonic API: Feishin,
  Symfonium, Tempo, Ultrasonic, Amperfy) and Jellyfin (`orbit-jellyfin`,
  videos, TV apps, GPU transcoding, DLNA by plugin); Snapcast and
  standalone DLNA dropped.
- [x] Nextcloud (`orbit-nextcloud`): files, calendar and contacts; the
  official `nextcloud` image (Apache) with PostgreSQL and Valkey; Nextcloud
  AIO left out (it drives Docker through the daemon's socket).
- [x] The four applications (Navidrome, Jellyfin, Immich, Nextcloud) run in
  containers, the one exception to "from Debian": their official images,
  on Debian's Podman through Quadlet (systemd units, no daemon), over a
  common `orbit-containers`. This settles the public repository question:
  none of them needs a third party's package there.
- [ ] WireGuard (`orbit-wireguard`) kept as planned, to be looked at again:
  CGNAT (no public IP, no way in; the VPS as the hub would solve it) and
  Tailscale, which the user already runs.
- [ ] Alexa, later: a Subsonic skill needs a public HTTPS endpoint; "My
  Media for Alexa" is a third party's; Bluetooth from the phone exposes
  nothing but takes no voice.
- [x] HTTPS through a local CA: Debian's Caddy (2.6.2, `orbit-proxy`) in
  front of the four containers, as the reverse proxy and the CA itself
  (`tls internal`); each service on its usual port, now HTTPS; the
  containers publish no ports. The root goes to every Orbit machine's
  certificate store and Firefox's policy, and to phones as a file and a QR.
- [x] Samba kept: besides Windows and macOS, it is what Android's file
  managers and many TVs speak.

The work is the action plan, §0.
