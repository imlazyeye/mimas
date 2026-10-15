fn main() -> std::process::ExitCode {
    lunacade::play("pong", &include!(concat!(env!("OUT_DIR"), "/pong.rs")))
}
