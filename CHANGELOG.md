# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [3.0.1-8] - 2027-01-02

### Fixed

- With encryption and swap for hibernation, the installed system could wait forever at boot for `/dev/mapper/soplos-swap`. dracut left the swap out of the `crypttab` of the initrd, because it is not active during the installation, so the initrd opened it as `luks-<UUID>` and `resume=` never found it. The LUKS entries of `/etc/crypttab` now carry `x-initrd.attach`, which makes dracut keep them, also for the root and a separate encrypted `/home`.

## [3.0.1-7] - 2026-12-30

### Changed

- The `rar` compressor is removed from the installed system in every edition (Boro, Tyron, Tyson and Sway), because it is proprietary software. `unrar` stays, so RAR archives can still be opened, and anyone who wants to create them installs `rar` by hand. No other package depends on it: only `xarchiver` and `ark` suggest it.

## [3.0.1-6] - 2026-12-24

### Optimized

- The presentation shown during the installation runs more smoothly on old machines. With the processor held to 30 % of one core, it goes from 20-33 to 41-47 frames per second. The scenes, the texts and the animations stay.
  - The grid of the background no longer moves: it was the costliest part, because it was drawn again on every frame.
  - The colors of the background fade from one scene to the next instead of being worked out on every frame.
  - The glow and the orange shades are plain gradients and shadows instead of live blurs. The small shades of the closing wall of apps are gone.
- The light or dark theme of the desktop is no longer asked every 4 seconds. The installer asks when it opens, when the desktop says that its theme changed and when the window gets the focus again, so the change is seen at once.
- Six images were 1254 pixels wide. The icon of the installer is now 256 pixels and the five of the presentation 512, like the others.

## [3.0.1-5] - 2026-12-21

### Fixed

- NVIDIA drivers on Linux 7.4, for real: the previous version tried the 580 patch and then the 550 patch on every source, and the 580 patch mixed the DRM and UVM changes. The patches are now those of nvidia-patches 1.7.2, one file per part and branch (550, 580, 590, 610 and 620), applied only to the branch found in `/usr/src` and with a check of its own for each part: DRM reset for 550, 580, 590 and 610, fbdev header for all five, UVM for 580, 590, 610 and 620. NVIDIA 620.85.02 already has them and is left untouched, and sources touched by an earlier 1.7.0 or 1.7.1 are repaired. The old 550 fallback is gone, so a 580 source no longer receives the 550 patch.

## [3.0.1-4] - 2026-12-21

### Added

- NVIDIA drivers on Linux 7.4: the patches that are applied to the DKMS sources before the module is built now include the ones for 7.4, which removed the plane and crtc `reset` hooks of DRM, `VM_SPECIAL` and `is_vm_hugetlb_page()`. They are the files `nvidia-580-kernel7.4.patch` (open modules 580, 590 and 610) and `nvidia-550-kernel7.4.patch` (Debian 550) of nvidia-patches, tried in that order and only on sources that still have the old DRM hooks, so NVIDIA 620, which already has the change, and the kernels before 7.4 are not affected.

## [3.0.1-3] - 2026-12-17

### Added

- Presentation: the Sway edition, with its own drawing (tiled windows and a bar at the bottom), its card in the editions scene and two scenes, and Soplos Terminal, in every edition, right after Store. The closing wall has the 22 apps in rows of eight, the last one centered.

### Changed

- The presentation texts no longer say three editions or three desktops: the title of the editions scene, the description of Soplos Linux and the closing text count Sway too.
- The footer of the sidebar shows Sway when it is the edition being installed.

## [3.0.1-2] - 2026-12-17

### Fixed

- The package did not ship `sway.json` in `/usr/share/soplos-linux-installer/editions/`, because `tauri.conf.json` listed only the Boro, Tyron and Tyson files. It is listed now, so the Sway edition data is installed with the package like the others.

## [3.0.1-1] - 2026-12-17

### Added

- Support for Soplos Linux Sway (`sway`) edition: edition detection, `sway.json` metadata,
  `greetd` live autologin cleanup (`[initial_session]` in `/etc/greetd/config.toml` and
  `/etc/soplos-sway/autologin`), and live keyboard layout switching via `swaymsg`.

## [3.0.1] - 2026-12-15

### Fixed

- After installing and restarting, the Wi-Fi had to be entered again. The network connections of the live session (Wi-Fi with its password, wired profiles) are now copied to the installed system, as Calamares does, keeping the root-only mode NetworkManager requires. If the copy fails, the installation goes on and the failure is written to the log.

## [3.0.0-9] - 2026-12-11

### Fixed

- With Limine or systemd-boot, GRUB was not fully removed. soplos-grub-theme depends on nothing, so it survived the purge and kept /etc/default/grub, /etc/grub.d/05_soplos_theme and its theme in /boot/grub, and the files of /boot/grub that no package owns stayed too. It is purged now with the GRUB packages (grub-efi-amd64-unsigned added, the current Debian name), and /boot/grub, /etc/default/grub, /etc/default/grub.d and /etc/grub.d are removed from the installed system. The ESP is not touched, so another system's GRUB on it stays.
- A failed GRUB purge was silently ignored. The installation still goes on (the system boots without it), but it is written to the log.

### Changed

- Presentation: the apps of the current Apps 3.0 presentation of soplos.org.
  - systemd-boot Editor and Limine Editor have their own scene, only with their boot loader, as GRUB Editor with GRUB.
  - Panel (optional), Welcome Live, SLI, ISO Builder and Repo Manager are not on the installed system: they appear only in the closing wall, now the 21 apps in three rows of seven.
  - The texts of the apps are the ones of the web.
- The installer addresses the user informally in every language, as in Spanish. German, Romanian, French, Portuguese and Russian were formal, in the interface and in the presentation. Romanian says "kernel" everywhere instead of "nucleu".

## [3.0.0-8] - 2026-12-09

### Fixed

- On real hardware the images of the window were drawn as black squares until
  something made them repaint. The previous revision forced the shared-memory
  rendering of WebKitGTK on every machine; it is now forced only in virtual
  machines, where it is needed, and on real hardware WebKitGTK uses its own
  renderer. Either variable set by the user is still respected.

## [3.0.0-7] - 2026-12-09

### Fixed

- In virtual machines, with WebKitGTK 2.54 the window showed only the parts that changed, in pieces and flickering. Turning off the DMA-BUF renderer of WebKitGTK, which kept the window from staying blank on virtual GPUs, is what triggers this in 2.54. The renderer now stays on and uses shared memory instead of the graphics card (`WEBKIT_DMABUF_RENDERER_FORCE_SHM`). Either variable set by the user is respected.

### Changed

- New fixed header across the top of the window, under the window buttons, in the style of Soplos ISO Builder 3.0 and Soplos Kernel Installer 3.0. It holds the icon, the title and the subtitle of the step and it moves the window; the step scrolls under it. The steps that need the whole height (location, disk, summary and installation) keep having none.
- New screenshots.

## [3.0.0-6] - 2026-12-08

### Fixed
- The package installation step (`apt-get install` for edition packages) also
  runs with `--no-install-recommends`, matching `full-upgrade`.
- The indeterminate progress bar (`src/App.svelte` and `.progress-fill` in
  `src/styles/global.css`) now uses `h-full` and explicit base dimensions
  (`display: block`, `height: 100%`, `width: 35%`) so it always renders in
  WebKitGTK.

## [3.0.0-5] - 2026-12-08

### Fixed
- The system update during installation (`apt-get full-upgrade`) now runs with
  `--no-install-recommends`, so upgrading existing packages no longer pulls in
  uninstalled `Recommends` such as `plasma-discover` on Tyson.

## [3.0.0-4] - 2026-12-06

### Fixed
- The installer no longer puts a picture as the background of the LightDM
  greeter of Tyron: the image declares none on purpose, so the greeter shows
  the wallpaper of each user. The edition data no longer names one.
- The new user takes the shell the image gives its live user (zsh in the
  Soplos images) instead of always `/bin/bash`, when the system has it.
- The new user is also in `systemd-journal`, so Soplos System Service can read
  the earlier boots from the system journal.
- The thin bar that slides while the installer updates itself, and the one at
  the bottom of the window, are seen again: the style of the bar made them
  relative, and without a height of their own they were drawn with none.

## [3.0.0-3] - 2026-12-02

### Changed
- The window that offers the update of the installer no longer keeps both
  buttons while it updates: the disabled one looked active, and "Continue
  without updating" did nothing. While it updates it has no buttons, its title
  says that the installer is being updated and the thin bar of the other
  Soplos apps slides under the text. If the update fails, the buttons come
  back so it can be tried again or the installation can continue with this
  version. The window is drawn by the version already installed, so an
  installer older than this one keeps showing the previous window while it
  updates to this one.

### Fixed
- Pressing Enter on the update window while it updated could start the update
  a second time.

## [3.0.0-2] - 2026-11-27

### Added
- Manual partitioning resizes existing partitions. An NTFS, ext or btrfs
  partition that is not in use has a Resize button: it is measured, and its
  new size is chosen with a slider or typed in GiB, between what its system
  uses plus a margin (10 %, at least 2 GiB) and the space it can take. The
  space freed takes new partitions. A shrunk partition keeps its data and
  takes no use; it can be given back its size while that space stays free, and
  Reset undoes everything. Partitions are not grown nor moved. The warning to
  keep a copy of the data shows whenever a partition shrinks.

### Fixed
- Alongside another system, with partitions that do not start or end on a
  MiB, the slider at its right end could leave "Next" disabled with no
  message. A shrunk partition and the space made after it now end on a MiB.
- Alongside another system, with a lot of free space after the partition, the
  slider could go past the size of the partition, which would have grown it
  instead of shrinking it. It now stops at its size.

## [3.0.0-1] - 2026-11-25

### Added
- From the live session the installer looks for a newer version of itself in
  the Soplos repository when it opens (`apt-get update` and
  `apt-cache policy`). If there is one, it offers to update: it installs the
  new `soplos-linux-installer`, closes and opens again. Without network,
  outside the live session or when it is already the latest, it says nothing.
  The installed system is copied from the squashfs, so the update stays in the
  live session.

### Fixed
- The installation left a second kernel next to the chosen one: the stock
  kernel of the image (`linux-soplos-v1`) came back in a newer version. The
  purge removed the image and headers of the kernel of the image but not its
  metapackage, and apt upgraded the metapackage to the newer kernel of the
  repository. The Soplos kernel metapackages of the image are now purged with
  it, except the one of the kernel installed.
- The corner of the window showed the Debian revision of a version without a
  stage ("3.0.0-1"). It now shows "3.0.0"; About still shows the whole
  version.

## [3.0.0] - 2026-11-17

First stable release.

### Added
- Manual partitioning offers the rest of the mount points of Calamares,
  `/opt`, `/srv`, `/usr` and `/var`, for those who give each one a partition
  of its own, and "Other (data)", a mount point written by hand (`/mnt/data`
  by default) for partitions of data. The mount point is checked in the
  window and again as root: a full path with plain characters, outside the
  folders of the system.
- More file systems: F2FS and JFS for the system, and exFAT and NTFS for
  data. An existing partition of data can be mounted as it is, without
  formatting it, and is written in the fstab.
- Partitions of data are mounted with `nofail`, so a disk that fails or is
  missing does not stop the boot. exFAT, NTFS and FAT32 belong to the user
  (uid 1000); NTFS goes through ntfs-3g. The package depends on `f2fs-tools`,
  `jfsutils` and `exfatprogs`.

### Fixed
- Manual partitioning gave `/boot` btrfs by default instead of ext4, the file
  system of the automatic layouts. Changing the use of a partition kept the
  file system of its previous use; each use now starts with its own default.
- FAT32 is no longer offered for `/` and the other mount points of the
  system: it keeps no Unix permissions and the system cannot live on it.

### Changed
- New screenshots of the nine steps, in English: Welcome, Location, Boot
  loader, Kernel, Disk, User, Summary, the presentation of the three editions
  and the end of the installation. The corner of the window shows the release
  and no longer a beta version.

## [3.0.0-3-beta] - 2026-11-15

### Fixed
- Installing alongside another Linux made a second swap partition even when
  the disk already had one, so the existing swap was left unused. A machine
  has one swap for all its systems now: when the disk already has a swap,
  Soplos always shares it as it is (written in its fstab, not formatted,
  and not encrypted when Soplos is), whatever the swap choice, and never
  makes another one. The disk step shows "The existing swap, shared" with
  its size instead of the swap choice, and so does the summary. With no
  swap on the disk the choice is the same as before.
- A swap partition marked as "use" (alongside, or in manual partitioning)
  was formatted again with `mkswap`, which gave it a new UUID and left the
  other system without swap. An existing swap is now used without
  formatting it.

## [3.0.0-2-beta] - 2026-11-14

### Fixed
- The folders of the new user (Documents, Downloads...) were made in
  English, because the helper runs every command with `LC_ALL=C`, which
  outweighed the language passed to `xdg-user-dirs-update`. At the first
  login the desktop asked to rename them to the system's language, and the
  bookmarks pointed to the English names. They are made now as the
  `setup-desktop.sh` of Calamares made them, with `su -` (a clean login
  environment that reads `/etc/default/locale`), so they are in the
  system's language from the start. A failure is written to the log.

## [3.0.0-1-beta] - 2026-11-14

### Added
- NumLock off on the installed system when it was turned off in the tools
  of Soplos Welcome Live (Tyron): the mark
  `/etc/soplos-linux-installer/numlock-off` of the live session makes the
  last step comment out the numlockx line of the greeter and purge
  numlockx, as the Tyron Calamares did.

## [3.0.0-beta] - 2026-11-14

### Added
- Kernel step, after the boot loader: the kind of installation, minimal
  (the image as it is), standard (drivers and the kernel chosen) or
  complete (and the system brought up to date with `apt-get full-upgrade`,
  preselected); and the Soplos kernels the repository has for the level of
  the processor, read as Soplos Kernel Installer reads them: stock (the
  recommended one), BORE + NTsync, Zen, RT and X3D, in their latest or
  their LTS branch. If the kernel chosen cannot be installed, the stock one
  is tried. The summary shows both. Alt+1 to Alt+7 open the steps.
- The latest stock Soplos kernel for the x86-64 level of the processor
  (`linux-soplos-v1` to `-v4`, detected as Soplos Kernel Installer does),
  installed before the drivers so they are built for it; the kernel of the
  image is then removed. If it cannot be installed, the kernel of the image
  stays.
- Drivers, with the hardware scan and the driver flows of Soplos Welcome:
  what the hardware does not need is removed (NVIDIA/CUDA without an NVIDIA
  GPU, AMD/ROCm without an AMD GPU, Broadcom without a Broadcom adapter,
  guest tools of virtual machines on real hardware or of another
  hypervisor) and what is missing is installed (AMD and Intel graphics,
  Wi-Fi firmware, audio, Bluetooth, printers, the guest tools of the
  virtual machine, VirtualBox Guest Additions, Mac fan and battery tools).
  NVIDIA: the 620 branch for Turing and newer, 580 for Maxwell and Pascal,
  with the Soplos DKMS patches; every other card stays on nouveau. Hybrid
  laptops get `prime-run`. A driver that fails does not stop the
  installation.

### Fixed
- GRUB: the `/etc/default/grub` of the image is kept, so the Soplos theme
  shows; only the kernel parameters the installation needs are added.
- The drivers the hardware does not need (VirtualBox Guest Additions,
  NVIDIA, the tools of another hypervisor) are removed before the new
  kernel is installed, so it does not build their DKMS modules for nothing.
- The x86-64 level of the processor is read from the dynamic linker, as
  Soplos Kernel Installer shows it, and no longer from the flags alone: an
  Intel N150 under Proxmox got the v2 kernel instead of v3.

## [3.0.0-alpha] - 2026-11-14

First version of the installer that replaces Calamares. Every screen is
written and the helper carries out the whole installation. The design is
in `DESIGN.md`.

### Added
- The window of the 3.0 family: no system frame, a light and a dark theme
  that follow the desktop, the About dialog (F1), 8 languages (English,
  Spanish, German, French, Italian, Portuguese, Romanian and Russian), and
  the steps in a sidebar; only the steps already reached can be opened
  again, and none once the installation has started.
- Welcome: the language of the installer and the requirements of the
  edition (disk, memory and internet stop the installation, the battery
  only warns), read from the data file of the edition.
- Location: a world map drawn from data built into the program, with a dot
  per time zone, zoom on the place chosen, and the time zone, language,
  formats and keyboard proposed from the place found by geolocation. The
  layout chosen is put on the live session to try it in a test field.
- Boot loader: GRUB, systemd-boot or Limine on UEFI, GRUB or Limine on BIOS,
  with how each one keeps Secure Boot.
- Disk: erase the disk, install alongside another system (the partition to
  shrink is measured and the space is split with a slider) or manual
  partitioning (GPT or MBR table, uses, file systems, new partitions at the
  start or the end of the free space, and the checks of each boot loader).
  One drawing of the disk shows it as it is, then as it will be.
  Encryption and swap (none, 8 GiB, or for hibernation).
- User: full name, username and computer name proposed from it, password
  with a strength guide, and root with the same password or its own.
- Summary: everything chosen, the disk as it will be, and what cannot be
  undone in plain words.
- Installation: a presentation of the edition, Soplos Linux, the three
  editions and the programs, in 8 languages, while the installation runs;
  the log under "Show details"; the progress bar of the other 3.0 programs.
- Finished: restarts the computer.
- The helper (`--helper`): partitions with sfdisk, shrinks NTFS, ext4 and
  btrfs, formats, LUKS2, btrfs subvolumes `@` and `@home`, copy of the
  system from the live image, fstab and crypttab, time zone, language,
  keyboard, computer name, the user, the display manager of each edition,
  the live packages out and Soplos Welcome in, GRUB, systemd-boot or Limine,
  the initramfs, and the live leftovers removed. With `--dry-run`
  (`SLI_DRY_RUN=1`) it only lists the commands.
- What differs between editions is in their data files
  (`/usr/share/soplos-linux-installer/editions/`).
- Keyboard: hold Alt to see the letter of each button, Alt and that letter
  press it; Alt+arrows go back and forth. Listed in the README.
