use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/icon.rc");
    println!("cargo:rerun-if-changed=web/favicon.ico");
    println!("cargo:rerun-if-env-changed=WINDOWS_RESOURCE_COMPILER");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let gnu = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    let compiler = env::var_os("WINDOWS_RESOURCE_COMPILER").unwrap_or_else(|| {
        if gnu {
            format!(
                "{}-windres",
                env::var("TARGET")
                    .unwrap()
                    .replace("-pc-windows-gnu", "-w64-mingw32")
            )
            .into()
        } else if cfg!(windows) {
            "rc.exe".into()
        } else {
            "llvm-rc".into()
        }
    });
    let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(if gnu {
        "icon.o"
    } else {
        "icon.res"
    });
    let mut command = Command::new(&compiler);
    if gnu {
        command
            .args(["-O", "coff", "-i", "packaging/windows/icon.rc", "-o"])
            .arg(&resource);
    } else {
        command
            .arg("/fo")
            .arg(&resource)
            .arg("packaging/windows/icon.rc");
    }
    let status = command.status().unwrap_or_else(|error| {
        panic!("Windows-Ressourcencompiler {compiler:?} nicht verfügbar: {error}")
    });
    assert!(
        status.success(),
        "Windows-Icon konnte nicht eingebettet werden"
    );
    println!("cargo:rustc-link-arg-bin=bombdamoon={}", resource.display());
}
