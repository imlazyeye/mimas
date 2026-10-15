fn main() -> std::process::ExitCode {
    lunacade::play(
        "motherload",
        &include!(concat!(env!("OUT_DIR"), "/motherload.rs")),
    )
}
