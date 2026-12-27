#![cfg_attr(not(test), no_std)]

pub mod servers;

#[cfg(test)]
mod tests {
    use crate::servers::{GameStatus, GameTitle, T68iSystem, TASK_TELEPHONY_MMS};
    use t68i_drivers::{AudioMode, DataBearer, DisplayMode, JoystickDir};
    use t68i_kernel::CapSet;

    #[test]
    fn microkernel_communicam_capture_stores_in_t68fs_and_sends_mms() {
        let mut sys = T68iSystem::new();
        sys.boot();
        assert_eq!(sys.scheduler.pick_next(), Some(TASK_TELEPHONY_MMS));

        let sent_bytes = sys.attach_communicam_and_send_mms().unwrap();
        assert_eq!(sent_bytes, 36_864);
        assert!(sys.communicam.attached);
        assert_eq!(sys.t68fs.media_items(), 1);
        assert_eq!(sys.modem.mms_sent, 1);
    }

    #[test]
    fn microkernel_incoming_call_pauses_game_triggers_photocall_and_resumes() {
        let mut sys = T68iSystem::new();
        sys.boot();
        assert!(sys.start_game(GameTitle::Erix).is_ok());
        assert_eq!(sys.game_status, GameStatus::Running(GameTitle::Erix));

        assert!(sys.handle_incoming_call(77).is_ok());
        assert_eq!(sys.game_status, GameStatus::PausedForCall(GameTitle::Erix));
        assert_eq!(sys.display.mode, DisplayMode::PhotoCall(77));
        assert_eq!(sys.audio.mode, AudioMode::MonophonicRing(880));

        sys.end_call_and_resume_game();
        assert_eq!(sys.game_status, GameStatus::Running(GameTitle::Erix));
        assert_eq!(sys.display.mode, DisplayMode::GameFrame);
        assert_eq!(sys.audio.mode, AudioMode::Silent);
    }

    #[test]
    fn microkernel_joystick_bt_irda_and_least_privilege_enforced() {
        let mut sys = T68iSystem::new();
        sys.boot();
        assert!(sys.move_joystick(JoystickDir::Press).is_ok());
        assert!(!sys.ipc_ui.is_empty());

        assert!(sys.send_bt_or_irda_score(true).is_ok());
        assert!(sys.send_bt_or_irda_score(false).is_ok());
        assert_eq!(sys.connectivity.bt_transfers, 1);
        assert_eq!(sys.connectivity.irda_transfers, 1);

        assert!(sys.open_wap2_hscsd().is_ok());
        assert_eq!(sys.modem.bearer, DataBearer::Hscsd);
        assert!(sys.ui_caps.require(CapSet::MODEM).is_err());
    }
}
