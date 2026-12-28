//! Build script for `pelta-desktop` (embeds the Win32 application icon on Windows).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(target_os = "windows")]
    {
        let resource_dir = std::path::Path::new("../../packaging/windows");
        let rc_file = resource_dir.join("pelta.rc");
        let ico_file = resource_dir.join("pelta.ico");
        println!("cargo:rerun-if-changed={}", rc_file.display());
        println!("cargo:rerun-if-changed={}", ico_file.display());
        embed_resource::compile(&rc_file, embed_resource::ParamsIncludeDirs([resource_dir]))
            .manifest_optional()
            .expect("embed Windows icon resource");
    }
}
