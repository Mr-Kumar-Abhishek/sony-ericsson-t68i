use t68i_drivers::{
    AudioDriver, CamError, CommuniCamDriver, ConnectivityDriver, ConnectivityError, DataBearer,
    DisplayMode, GsmModemDriver, JoystickDir, JoystickDriver, MmsMessage, ModemError,
    NorFlashDriver, PmuDriver, StnDisplayDriver,
};
use t68i_kernel::{
    CapError, CapSet, FsError, IpcEndpoint, IrqRing, IrqSource, Message, Scheduler, SramBudget,
    SysTimer, T68Fs, TaskControlBlock, TaskState,
};

pub const TASK_DISPLAY_UI: u8 = 1;
pub const TASK_TELEPHONY_MMS: u8 = 2;
pub const TASK_COMMUNICAM: u8 = 3;
pub const TASK_CONNECTIVITY: u8 = 4;
pub const TASK_PIM_GAMES: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameTitle {
    Erix,
    NavalFleet,
    Arizona,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Idle,
    Running(GameTitle),
    PausedForCall(GameTitle),
}

/// Complete isolated micro-kernel + user-space server state for Sony Ericsson T68i.
pub struct T68iSystem {
    pub scheduler: Scheduler<8>,
    pub ipc_ui: IpcEndpoint<16>,
    pub irq_ring: IrqRing<16>,
    pub sram: SramBudget,
    pub t68fs: T68Fs,
    pub timer: SysTimer,

    pub display: StnDisplayDriver,
    pub joystick: JoystickDriver,
    pub communicam: CommuniCamDriver,
    pub modem: GsmModemDriver,
    pub connectivity: ConnectivityDriver,
    pub audio: AudioDriver,
    pub pmu: PmuDriver,
    pub flash: NorFlashDriver,

    pub game_status: GameStatus,
    pub ui_caps: CapSet,
    pub telephony_caps: CapSet,
    pub cam_caps: CapSet,
    pub conn_caps: CapSet,
    pub pim_caps: CapSet,
}

impl Default for T68iSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl T68iSystem {
    pub const fn new() -> Self {
        Self {
            scheduler: Scheduler::new(),
            ipc_ui: IpcEndpoint::new(),
            irq_ring: IrqRing::new(),
            sram: SramBudget::new(),
            t68fs: T68Fs::new(),
            timer: SysTimer::new(15_000),

            display: StnDisplayDriver::new(),
            joystick: JoystickDriver::new(),
            communicam: CommuniCamDriver::new(),
            modem: GsmModemDriver::new(),
            connectivity: ConnectivityDriver::new(),
            audio: AudioDriver::new(),
            pmu: PmuDriver::new(),
            flash: NorFlashDriver::new(),

            game_status: GameStatus::Idle,
            ui_caps: CapSet::DISPLAY.union(CapSet::JOYSTICK),
            telephony_caps: CapSet::MODEM.union(CapSet::AUDIO).union(CapSet::T68FS),
            cam_caps: CapSet::COMMUNICAM.union(CapSet::T68FS),
            conn_caps: CapSet::CONNECTIVITY,
            pim_caps: CapSet::T68FS.union(CapSet::DISPLAY),
        }
    }

    pub fn boot(&mut self) {
        let _ = self.sram.alloc(16 * 1024);
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_TELEPHONY_MMS,
            "telephony_mms",
            40,
            self.telephony_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_DISPLAY_UI,
            "display_ui",
            30,
            self.ui_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_COMMUNICAM,
            "communicam",
            25,
            self.cam_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_CONNECTIVITY,
            "connectivity",
            20,
            self.conn_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_PIM_GAMES,
            "pim_games",
            15,
            self.pim_caps,
        ));
        self.display.set_mode(DisplayMode::StandbyWallpaper);
    }

    pub fn tick(&mut self, delta_ms: u64) {
        self.timer.advance(delta_ms);
        let _ = self.irq_ring.push(IrqSource::TimerTick);
        if self.timer.is_backlight_expired() && self.display.backlight_on {
            self.display.set_backlight(false);
        }
    }

    pub fn move_joystick(&mut self, dir: JoystickDir) -> Result<(), CapError> {
        self.ui_caps.require(CapSet::JOYSTICK)?;
        self.joystick.move_stick(dir);
        self.timer.record_activity();
        self.display.set_backlight(true);
        let _ = self.irq_ring.push(IrqSource::Joystick);
        let _ = self
            .ipc_ui
            .send(Message::new(TASK_DISPLAY_UI, 1, dir as u32, 0));
        Ok(())
    }

    pub fn attach_communicam_and_send_mms(&mut self) -> Result<usize, MmsWorkflowError> {
        self.cam_caps
            .require(CapSet::COMMUNICAM.union(CapSet::T68FS))
            .map_err(MmsWorkflowError::Cap)?;
        self.telephony_caps
            .require(CapSet::MODEM)
            .map_err(MmsWorkflowError::Cap)?;

        self.communicam.attach();
        let _ = self.irq_ring.push(IrqSource::CommuniCamPlug);
        let frame = self
            .communicam
            .capture_vga()
            .map_err(MmsWorkflowError::Cam)?;
        self.t68fs
            .store_media(frame.jpeg_bytes)
            .map_err(MmsWorkflowError::Fs)?;
        self.modem
            .send_mms(MmsMessage {
                has_image: true,
                payload_bytes: frame.jpeg_bytes,
            })
            .map_err(MmsWorkflowError::Modem)?;
        Ok(frame.jpeg_bytes)
    }

    pub fn start_game(&mut self, game: GameTitle) -> Result<(), CapError> {
        self.pim_caps.require(CapSet::DISPLAY)?;
        self.game_status = GameStatus::Running(game);
        self.display.set_mode(DisplayMode::GameFrame);
        Ok(())
    }

    pub fn handle_incoming_call(&mut self, caller_id: u16) -> Result<(), ModemError> {
        let _ = self.irq_ring.push(IrqSource::IncomingCall);
        if let GameStatus::Running(game) = self.game_status {
            self.game_status = GameStatus::PausedForCall(game);
            self.scheduler
                .set_state(TASK_PIM_GAMES, TaskState::Suspended);
        }
        self.display.set_backlight(true);
        self.display.set_mode(DisplayMode::PhotoCall(caller_id));
        self.audio.play_monophonic_ring(880, true);
        self.modem.answer_call(caller_id)
    }

    pub fn end_call_and_resume_game(&mut self) {
        self.modem.hang_up();
        self.audio.stop();
        if let GameStatus::PausedForCall(game) = self.game_status {
            self.game_status = GameStatus::Running(game);
            self.scheduler.set_state(TASK_PIM_GAMES, TaskState::Ready);
            self.display.set_mode(DisplayMode::GameFrame);
        }
    }

    pub fn send_bt_or_irda_score(
        &mut self,
        use_bluetooth: bool,
    ) -> Result<(), ConnectivityError> {
        self.connectivity.set_bluetooth(true);
        self.connectivity.set_irda(true);
        if use_bluetooth {
            let _ = self.irq_ring.push(IrqSource::Bluetooth);
            self.connectivity.send_bt_obex()
        } else {
            let _ = self.irq_ring.push(IrqSource::IrDa);
            self.connectivity.send_irda_frame()
        }
    }

    pub fn open_wap2_hscsd(&mut self) -> Result<(), ModemError> {
        self.modem.open_wap2_session(DataBearer::Hscsd)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmsWorkflowError {
    Cap(CapError),
    Cam(CamError),
    Fs(FsError),
    Modem(ModemError),
}
