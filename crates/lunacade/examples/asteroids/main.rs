fn main() -> std::process::ExitCode {
    lunacade::play(
        "asteroids",
        &include!(concat!(env!("OUT_DIR"), "/asteroids.rs")),
    )
}
