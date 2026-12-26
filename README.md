# Motorola RAZR V3 Micro-Kernel Rust OS (`moto-razr-v3`)

**Live Site (Features & Reports):** [https://mr-kumar-abhishek.github.io/moto-razr-v3/](https://mr-kumar-abhishek.github.io/moto-razr-v3/)  
**Reference:** [Throwback Tech Thursday: Moto RAZR V3 — An Icon Revisited (Gizmochina)](https://www.gizmochina.com/2019/07/25/throwback-tech-thursday-moto-razr-v3-icon-revisited/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)

A freestanding `#![no_std]` `#![no_main]` **micro-kernel** operating system and bare-metal firmware image written in pure Rust (zero external crates, zero WASM) modeled on the **Motorola RAZR V3** (2004).

## Target Specifications

| Subsystem | Motorola RAZR V3 Specification | Micro-Kernel OS Implementation |
|---|---|---|
| **Platform / CPU** | Motorola Neptune (ARM7TDMI-S / ARMv4T) | Freestanding `#![no_std]` `#![no_main]` boot & linker scripts (`AArch64` + `ARMv4T` Neptune) |
| **Main Display** | 2.2" TFT LCD, **176 × 220**, **262K colors** | `Rgb666` 18-bit packed color model + lid-aware `DualDisplayDriver` |
| **External Display** | Secondary CSTN CLI, **96 × 80**, **65K colors** | `Rgb565` secondary CLI display for Caller ID, time, and closed-lid selfie mirror |
| **Form Factor & Keypad** | **13.9 mm** anodized aluminum clamshell, etched metal keypad + **blue EL backlight** | Hall-effect lid sensor (`Open`/`Closed`), etched keypad matrix, blue EL PWM backlight |
| **Camera** | Rear **VGA 0.3 MP** (`640×480` photo, `176×144` QCIF video), 4× digital zoom | `VgaCameraDriver` + closed-lid external-screen self-portrait mirror |
| **Memory & Storage** | **5.5 MB** internal NOR flash (`1,408 × 4 KB` sectors), **no** memory card slot | 256 KB SRAM budget + `P2kFs` 5.5 MB flash filesystem |
| **Network & Connectivity** | Quad-band **GSM 850/900/1800/1900**, **GPRS Class 10**, **Bluetooth 1.2**, **Mini-USB** | Baseband UART + SIM, Bluetooth 1.2 (HSP/OBEX), Mini-USB P2K/AT |
| **Sound & Battery** | **24-voice polyphonic** + **MP3** ringtones, vibration; **680 mAh** Li-Ion (BA700, 280h standby / 7h talk) | `AudioDriver` (24-ch + MP3 + vibration) + `PmuDriver` (680 mAh BA700) |

## Micro-Kernel Architecture

```
crates/razr-arch     ──  _start boot asm, exception vectors, MMIO, nostdlib intrinsics
crates/razr-kernel   ──  IPC mailboxes, capability tokens, priority scheduler, IRQ ring, 1kHz timer, 5.5MB P2kFs
crates/razr-drivers  ──  Dual LCD (176x220 + 96x80), blue EL clamshell, VGA camera, GSM/GPRS, BT 1.2, 24-ch/MP3, 680mAh PMU
crates/razr-os       ──  #![no_std] #![no_main] firmware + isolated user-space servers (Compositor, Telephony, CameraMedia, Connectivity, Apps)
```

## Build & Verify

```bash
# Run all unit & micro-kernel integration tests across the workspace
make test

# Build freestanding bare-metal ELF and raw 5.5 MB-constrained firmware binary
make size

# Inspect ELF headers and sections
readelf -h -l -S target/release/razr-os
```
