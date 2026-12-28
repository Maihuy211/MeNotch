use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/app.rc");
    println!("cargo:rerun-if-changed=assets/MeNotch.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = manifest_dir.join("assets").join("app.rc");
    let assets_dir = manifest_dir.join("assets");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let obj_path = out_dir.join("menotch_icon.o");
        let windres_candidates = ["windres", r"C:\msys64\ucrt64\bin\windres.exe"];
        for tool in windres_candidates {
            if let Ok(status) = Command::new(tool)
                .arg("-I")
                .arg(&assets_dir)
                .arg("-O")
                .arg("coff")
                .arg(&rc_path)
                .arg("-o")
                .arg(&obj_path)
                .status()
            {
                if status.success() {
                    println!("cargo:rustc-link-arg-bin=MeNotch={}", obj_path.display());
                    return;
                }
            }
        }
        println!("cargo:warning=windres not found; MeNotch.exe built without embedded .ico resource");
    } else {
        let res_path = out_dir.join("menotch_icon.res");
        if let Ok(status) = Command::new("rc")
            .arg("/nologo")
            .arg("/i")
            .arg(&assets_dir)
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg-bin=MeNotch={}", res_path.display());
                return;
            }
        }
        println!("cargo:warning=rc.exe not found; MeNotch.exe built without embedded .ico resource");
    }
}
