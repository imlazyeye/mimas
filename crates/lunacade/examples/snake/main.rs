fn main() -> std::process::ExitCode {
    lunacade::play("snake", &include!(concat!(env!("OUT_DIR"), "/snake.rs")))
}
