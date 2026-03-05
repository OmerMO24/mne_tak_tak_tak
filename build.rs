fn main() {
    cc::Build::new()
        .file("asm/k.s")
        .flag("-mavx2")
        .flag("-mfma")
        .compile("k_asm");
    println!("cargo::rerun-if-changed=asm/k.s");
}
