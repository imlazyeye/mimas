fn main() -> std::process::ExitCode {
    lunacade::play("swarm", &include!(concat!(env!("OUT_DIR"), "/swarm.rs")))
}
