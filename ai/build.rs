//! The helper needs its libraries beside it: the one of Handy, the graphics card, and one for every kind of processor.
//! Cargo leaves them in a folder with a name nobody knows, so they are put where `WHATSLIGHT_LIBRARIES` says.

use std::path::Path;

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-env-changed=WHATSLIGHT_LIBRARIES");
    println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    let Some(target) = std::env::var_os("WHATSLIGHT_LIBRARIES") else { return Ok(()) };
    let target = Path::new(&target);
    std::fs::create_dir_all(target)?;
    for name in ["DEP_TRANSCRIBE_CPP_LIB_DIR", "DEP_TRANSCRIBE_CPP_MODULE_DIR"] {
        println!("cargo:rerun-if-env-changed={name}");
        let Some(folder) = std::env::var_os(name) else { continue };
        for entry in std::fs::read_dir(folder)? {
            let path = entry?.path();
            let Some(file) = path.file_name().and_then(|file| file.to_str()) else { continue };
            // libtranscribe.so and libtranscribe.so.0.6 are links to libtranscribe.so.0.6.0, and programs ask for the
            // second one. The parts for a processor or graphics card are files without a version.
            let link = path.symlink_metadata()?.is_symlink();
            if file.contains(".so.") && link || file.ends_with(".so") && !link {
                std::fs::copy(&path, target.join(file))?;
                println!("cargo:rerun-if-changed={}", target.join(file).display());
            }
        }
    }
    Ok(())
}
