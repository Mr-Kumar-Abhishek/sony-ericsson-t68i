# Sony Ericsson T68i Micro-Kernel Rust OS (`sony-ericsson-t68i`)

**Live Site (Features & Reports):** [https://mr-kumar-abhishek.github.io/sony-ericsson-t68i/](https://mr-kumar-abhishek.github.io/sony-ericsson-t68i/)  
**Reference:** [Sony Ericsson T68i Specifications (GSMArena)](https://m.gsmarena.com/sony_ericsson_t68i-325.php)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)

A freestanding `#![no_std]` `#![no_main]` **micro-kernel** operating system and bare-metal firmware image written in pure Rust (zero external crates, zero WASM) modeled on the **Sony Ericsson T68i** (2002, Arctic Blue).

## Target Specifications

| Subsystem | Sony Ericsson T68i Specification | Micro-Kernel OS Implementation |
|---|---|---|
| **Platform / CPU** | Dual-controller (AVR UI MCU + ARM7TDMI baseband) | Freestanding `#![no_std]` `#![no_main]` boot & linker scripts (`AArch64` + `ARMv4T` Ericsson) |
| **Display** | STN, **101 × 80**, **256 colors** | `Rgb332` 8-bit color model + `StnDisplayDriver` (wallpapers, Photo Call, screensaver) |
| **Navigation & Input** | 5-way **Joystick**, numeric keypad, side volume keys | `JoystickDriver` (`Up`/`Down`/`Left`/`Right`/`Press`) + `SideKey` volume control |
| **Camera Accessory** | Optional clip-on **MCA-25 CommuniCam** (`640×480` VGA) | Hot-pluggable `CommuniCamDriver` attaching to `T68Fs` and MMS payload pipeline |
| **Memory & Storage** | **1 MB** shared dynamic NOR flash (no card slot) | 128 KB SRAM budget + `T68Fs` enforcing 500×8 contacts, 10/10/10 calls, 300 events, 1,000s voice memo |
| **Network & Connectivity** | Tri-band **GSM 900/1800/1900**, **GPRS Class 4**, **HSCSD**, **Bluetooth 1.0b**, **IrDA**, **WAP 2.0**, **MMS** | `GsmModemDriver` (MMS/WAP 2.0/HSCSD) + `ConnectivityDriver` (Bluetooth 1.0b OBEX + IrDA) |
| **Audio & Games** | Monophonic ringtones + Composer, vibration; *Erix*, *Naval Fleet*, *Arizona* | `AudioDriver` + `PimGamesServer` with automatic game pause/resume on incoming calls |
| **Battery** | Removable **700 mAh** Li-Ion (BST-14, 300h standby / 11h talk) | `PmuDriver` modeling BST-14 telemetry + `NorFlashDriver` (`256 × 4 KB` sectors) |

## Micro-Kernel Architecture

```
crates/t68i-arch     ──  _start boot asm, exception vectors, MMIO, nostdlib intrinsics
crates/t68i-kernel   ──  IPC mailboxes, capability tokens, priority scheduler, IRQ ring, 1kHz timer, 1MB T68Fs
crates/t68i-drivers  ──  101x80 256-color STN, 5-way joystick, MCA-25 CommuniCam, GSM/GPRS/HSCSD/MMS, BT 1.0b, IrDA, 700mAh BST-14
crates/t68i-os       ──  #![no_std] #![no_main] firmware + isolated user-space servers (DisplayUi, TelephonyMms, CommuniCam, Connectivity, PimGames)
```

## Build & Verify

```bash
# Run all unit & micro-kernel integration tests across the workspace
make test

# Build freestanding bare-metal ELF and raw 1 MB-constrained firmware binary
make size

# Inspect ELF headers and sections
readelf -h -l -S target/release/t68i-os
```
