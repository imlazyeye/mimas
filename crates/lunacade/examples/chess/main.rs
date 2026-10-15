fn main() -> std::process::ExitCode {
    lunacade::play("chess", &include!(concat!(env!("OUT_DIR"), "/chess.rs")))
}
