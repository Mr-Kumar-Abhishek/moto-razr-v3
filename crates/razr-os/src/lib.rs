#![cfg_attr(not(test), no_std)]

pub mod servers;

use razr_drivers::audio::AudioDriver;
use razr_drivers::camera::VgaCameraDriver;
use razr_drivers::clamshell::{ClamshellController, LidState};
use razr_drivers::connectivity::{BtState, ConnectivityDriver};
use razr_drivers::display::DualDisplayDriver;
use razr_drivers::flash::NorFlashMmio;
use razr_drivers::gsm_modem::GsmModem;
use razr_drivers::pmu::PmuDriver;
use razr_kernel::cap::{CapRights, CapabilityTable, ServiceId};
use razr_kernel::ipc::{IpcBus, Message};
use razr_kernel::irq::{IrqRing, IrqSource};
use razr_kernel::mem::MemoryBudget;
use razr_kernel::p2kfs::{FileKind, P2kFs};
use razr_kernel::task::{Priority, Scheduler};
use razr_kernel::timer::SystemTimer;

use crate::servers::{
    AnodizedTheme, AppsServer, TelephonyServer, OP_CAPTURE_PHOTO, OP_INCOMING_CALL, OP_LID_CHANGED,
    OP_OBEX_SEND,
};

/// Top-level Motorola RAZR V3 micro-kernel operating system state.
pub struct RazrMicrokernelOs {
    pub caps: CapabilityTable,
    pub ipc: IpcBus,
    pub irqs: IrqRing,
    pub sched: Scheduler,
    pub timer: SystemTimer,
    pub mem: MemoryBudget,
    pub fs: P2kFs,
    pub display: DualDisplayDriver,
    pub clamshell: ClamshellController,
    pub camera: VgaCameraDriver,
    pub modem: GsmModem,
    pub conn: ConnectivityDriver,
    pub audio: AudioDriver,
    pub pmu: PmuDriver,
    pub flash: NorFlashMmio,
    pub telephony: TelephonyServer,
    pub apps: AppsServer,
    pub theme: AnodizedTheme,
}

impl Default for RazrMicrokernelOs {
    fn default() -> Self {
        Self::new()
    }
}

impl RazrMicrokernelOs {
    pub const fn new() -> Self {
        Self {
            caps: CapabilityTable::new(),
            ipc: IpcBus::new(),
            irqs: IrqRing::new(),
            sched: Scheduler::new(),
            timer: SystemTimer::new(),
            mem: MemoryBudget::new(),
            fs: P2kFs::new(),
            display: DualDisplayDriver::new(),
            clamshell: ClamshellController::new(),
            camera: VgaCameraDriver::new(),
            modem: GsmModem::new(),
            conn: ConnectivityDriver::new(),
            audio: AudioDriver::new(),
            pmu: PmuDriver::new(),
            flash: NorFlashMmio::new(),
            telephony: TelephonyServer::new(),
            apps: AppsServer::new(),
            theme: AnodizedTheme::Silver,
        }
    }

    /// Boot the micro-kernel: spawn isolated servers and seed 5.5 MB P2kFs assets.
    pub fn boot(&mut self) {
        let _ = self.sched.spawn(ServiceId::Compositor, Priority::High);
        let _ = self.sched.spawn(ServiceId::Telephony, Priority::Realtime);
        let _ = self.sched.spawn(ServiceId::CameraMedia, Priority::Normal);
        let _ = self.sched.spawn(ServiceId::Connectivity, Priority::Normal);
        let _ = self.sched.spawn(ServiceId::Apps, Priority::Normal);

        let _ = self.mem.reserve(32_768);
        let _ = self
            .fs
            .write_file(b"hello_moto.mp3", FileKind::RingtoneMp3, 256_000);
        let _ = self
            .fs
            .write_file(b"razr_boot.mid", FileKind::RingtoneMidi, 24_000);
        self.display.flush_line(b"HELLO MOTO RAZR V3");
    }

    /// Advance one micro-kernel tick: drain IRQs into IPC messages, schedule, and dispatch.
    pub fn step_tick(&mut self, delta_ms: u64) {
        self.timer.advance(delta_ms);

        while let Some(irq) = self.irqs.pop() {
            match irq {
                IrqSource::LidHallSensor(open) => {
                    let msg =
                        Message::new(ServiceId::Kernel, OP_LID_CHANGED, [open as u32, 0, 0, 0]);
                    let _ = self.ipc.send(ServiceId::Compositor, msg);
                }
                IrqSource::BasebandUart => {
                    let msg = Message::new(ServiceId::Kernel, OP_INCOMING_CALL, [1, 0, 0, 0]);
                    let _ = self.ipc.send(ServiceId::Telephony, msg);
                }
                IrqSource::UsbVbus(plugged) => {
                    self.conn.usb_connected = plugged;
                    self.pmu.set_usb_charging(plugged);
                }
                _ => {}
            }
        }

        let _ = self.sched.schedule_next();
        self.dispatch_ipc();
    }

    /// Request CameraMedia server to capture a VGA photo into 5.5 MB P2kFs.
    pub fn request_vga_capture(&mut self) -> bool {
        let msg = Message::new(ServiceId::Apps, OP_CAPTURE_PHOTO, [0; 4]);
        let ok = self.ipc.send(ServiceId::CameraMedia, msg);
        if ok {
            self.dispatch_ipc();
        }
        ok
    }

    /// Request Connectivity server to send a file over Bluetooth 1.2 OBEX.
    pub fn request_bt_obex(&mut self, bytes: u32) -> bool {
        self.conn.set_bluetooth(BtState::Discoverable);
        let msg = Message::new(ServiceId::Apps, OP_OBEX_SEND, [bytes, 0, 0, 0]);
        let ok = self.ipc.send(ServiceId::Connectivity, msg);
        if ok {
            self.dispatch_ipc();
        }
        ok
    }

    fn dispatch_ipc(&mut self) {
        while let Some(msg) = self.ipc.recv(ServiceId::Compositor) {
            if msg.opcode == OP_LID_CHANGED
                && self.caps.check(
                    ServiceId::Compositor,
                    CapRights::DISPLAY.union(CapRights::CLAMSHELL),
                )
            {
                let open = msg.payload[0] != 0;
                self.clamshell.set_lid(if open {
                    LidState::Open
                } else {
                    LidState::Closed
                });
                self.display.set_lid_open(open);
                self.display.flush_line(if open {
                    b"RAZR V3 OPEN"
                } else {
                    b"CLI 96x80 READY"
                });
            }
        }

        while let Some(msg) = self.ipc.recv(ServiceId::Telephony) {
            if msg.opcode == OP_INCOMING_CALL
                && self.caps.check(
                    ServiceId::Telephony,
                    CapRights::BASEBAND.union(CapRights::AUDIO),
                )
            {
                self.telephony.in_call = true;
                self.telephony.last_caller_id = msg.payload[0];
                self.audio.trigger_incoming_ring(true);
                self.display.flush_line(b"INCOMING CALL");
            }
        }

        while let Some(msg) = self.ipc.recv(ServiceId::CameraMedia) {
            if msg.opcode == OP_CAPTURE_PHOTO
                && self.caps.check(
                    ServiceId::CameraMedia,
                    CapRights::CAMERA.union(CapRights::FLASH),
                )
            {
                let lid_open = self.clamshell.lid == LidState::Open;
                self.camera.open_viewfinder(lid_open);
                if !lid_open {
                    self.display.ext_mirror_mode = true;
                }
                let size = self.camera.capture();
                if self
                    .fs
                    .write_file(b"vga_shot.jpg", FileKind::PhotoVga, size)
                {
                    self.flash.record_write();
                }
            }
        }

        while let Some(msg) = self.ipc.recv(ServiceId::Connectivity) {
            if msg.opcode == OP_OBEX_SEND
                && self
                    .caps
                    .check(ServiceId::Connectivity, CapRights::BLUETOOTH)
            {
                let _ = self.conn.obex_send(msg.payload[0]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn microkernel_lid_close_routes_to_external_cli_and_kills_blue_el() {
        let mut os = RazrMicrokernelOs::new();
        os.boot();
        assert!(os.display.main_active);
        assert_eq!(os.clamshell.blue_el_backlight_pct, 100);

        assert!(os.irqs.push(IrqSource::LidHallSensor(false)));
        os.step_tick(10);

        assert!(!os.display.main_active);
        assert!(os.display.ext_active);
        assert_eq!(os.clamshell.blue_el_backlight_pct, 0);
        assert!(os.clamshell.keypad_locked);
    }

    #[test]
    fn microkernel_closed_lid_camera_enables_mirror_and_saves_to_p2kfs() {
        let mut os = RazrMicrokernelOs::new();
        os.boot();
        let initial_files = os.fs.file_count();

        assert!(os.irqs.push(IrqSource::LidHallSensor(false)));
        os.step_tick(10);
        assert!(os.request_vga_capture());

        assert!(os.camera.external_mirror_active);
        assert!(os.display.ext_mirror_mode);
        assert_eq!(os.fs.file_count(), initial_files + 1);
        assert_eq!(os.flash.write_ops, 1);
    }

    #[test]
    fn microkernel_incoming_call_triggers_mp3_ring_and_bluetooth_obex() {
        let mut os = RazrMicrokernelOs::new();
        os.boot();
        assert!(os.irqs.push(IrqSource::BasebandUart));
        os.step_tick(10);
        assert!(os.telephony.in_call);
        assert!(os.audio.mp3_playing);

        assert!(os.request_bt_obex(16_384));
        assert_eq!(os.conn.bt_bytes_transferred, 16_384);
    }
}
