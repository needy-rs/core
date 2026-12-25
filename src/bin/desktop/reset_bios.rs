{
    include!("reset_slot.rs");
    g = Game::new();
    reset_wrist!(g);
    runner = Runner::new();
    last_day = g.status.get(StatusType::DayIndex);
    last_part = g.status.get(StatusType::DayPart);
    last_saved_day = -1;
    basic_opened = false;
    load_entry = false;
    just_loaded = false;
    (boot_menu, boot_info) = needy::boot::start(&settings, &saves_dir);
    boot_dm = None;
    boot_dd_open = false;
    boot_dd_scroll = 0.0;
    welcome = None;
    boot_stage = 0;
    boot_frames = 0;
    boot_sound_stage = u8::MAX;
}
