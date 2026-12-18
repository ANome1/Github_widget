use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    // Les ressources Windows ne servent qu'à l'exe ; sous un autre système (capture du
    // README), rien à embarquer.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    let assets = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets");
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers = format!(
        "{},{},{},0",
        env::var("CARGO_PKG_VERSION_MAJOR").unwrap(),
        env::var("CARGO_PKG_VERSION_MINOR").unwrap(),
        env::var("CARGO_PKG_VERSION_PATCH").unwrap(),
    );
    let rc_path = |name: &str| {
        assets
            .join(name)
            .display()
            .to_string()
            .replace('\\', "\\\\")
    };

    let script = format!(
        r#"#define RT_MANIFEST 24

1 ICON "{icon}"
1 RT_MANIFEST "{manifest}"

1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040C04B0"
    BEGIN
      VALUE "FileDescription", "Widget de contributions"
      VALUE "ProductName", "Contributions"
      VALUE "FileVersion", "{version}"
      VALUE "ProductVersion", "{version}"
      VALUE "OriginalFilename", "contrib-widget.exe"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x040C, 1200
  END
END
"#,
        icon = rc_path("icon.ico"),
        manifest = rc_path("app.manifest"),
    );

    let out: PathBuf = Path::new(&env::var("OUT_DIR").unwrap()).join("app.rc");
    fs::write(&out, script).expect("app.rc non écrit");
    embed_resource::compile(&out, embed_resource::NONE)
        .manifest_required()
        .expect("ressources Windows non compilées");
}
