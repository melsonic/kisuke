fn main() {
    println!("cargo:rerun-if-changed=assets/kisuke.rc");
    println!("cargo:rerun-if-changed=assets/kisuke.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile_for("assets/kisuke.rc", ["devlab"], embed_resource::NONE)
            .manifest_required()
            .expect("Could not embed the Kisuke icon");
    }
}
