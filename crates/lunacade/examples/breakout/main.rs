fn main() -> std::process::ExitCode {
    lunacade::play(
        "breakout",
        &include!(concat!(env!("OUT_DIR"), "/breakout.rs")),
    )
}
