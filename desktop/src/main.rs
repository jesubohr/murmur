#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod cli;
mod desktop;
mod gpu;
mod i18n;
mod language;
mod llm;
mod logger;
mod models;
mod pipeline;
mod platform;
mod settings;
mod stt;
mod ui;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(debug_assertions)]
    if args.first().is_some_and(|arg| arg == "--preview") {
        desktop::preview(args.into_iter().skip(1));
        return Ok(());
    }
    let test_mode = args.first().is_some_and(|a| a == "--test" || a == "--bench");
    logger::init(test_mode);
    log::info!("main reached {} ms after process creation", logger::since_process_start_ms());
    let eloq_dir = std::env::current_exe()?.parent().unwrap().join("eloq");
    if test_mode {
        return cli::run(&args, &eloq_dir);
    }
    desktop::run(eloq_dir)
}
