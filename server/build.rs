use protox::prost::Message;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    const FILE: &str = "proto/vault.proto";
    println!("cargo:rerun-if-changed={FILE}");
    let path = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("vault.bin");
    let descriptors = protox::compile([FILE], ["proto"])?;
    std::fs::write(&path, descriptors.encode_to_vec())?;
    connectrpc_build::Config::new()
        .files(&["vault.proto"])
        .emit_rerun_directives(false)
        .gate_client_feature(true)
        .descriptor_set(path)
        .include_file("_connectrpc.rs")
        .compile()?;
    Ok(())
}
