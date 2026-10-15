fn main() -> std::process::ExitCode {
    lunacade::play("new", &include!(concat!(env!("OUT_DIR"), "/new.rs")))
}
