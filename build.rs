fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("xtensa") || target.contains("esp") || target.contains("riscv32imc") {
        println!("cargo:rustc-link-arg-bins=-Tlinkall.x");
        // defmt.x is already provided by .cargo/config.toml
    }
}
