use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    let stdlib_dir = PathBuf::from(format!("{manifest_dir}/stdlib"));
    let include_dir = stdlib_dir.join("include");
    let build_dir = stdlib_dir.join("build");

    fs::create_dir_all(&build_dir).expect("failed to create stdlib/build");

    let stdlib_lib = build_dir.join("libbmtl.a");
    let c_files = ["syscall.c", "string.c", "io.c", "crt0.c"];
    let mut object_files = Vec::new();

    for file in c_files {
        let src = stdlib_dir.join(file);
        let obj = build_dir.join(file.strip_suffix(".c").unwrap().to_owned() + ".o");

        let status = Command::new("cc")
            .args([
                "-ffreestanding",
                "-fno-stack-protector",
                "-O2",
                "-I",
                include_dir.to_str().unwrap(),
                "-c",
                src.to_str().unwrap(),
                "-o",
                obj.to_str().unwrap(),
            ])
            .status()
            .expect("failed to invoke cc");

        assert!(status.success(), "failed to compile {file}");

        object_files.push(obj);

        println!("cargo:rerun-if-changed={}", src.display());
    }

    println!("cargo:rerun-if-changed={}", include_dir.display());

    let mut ar = Command::new("ar");
    ar.arg("rcs");
    ar.arg(stdlib_lib.to_str().unwrap());

    for obj in &object_files {
        ar.arg(obj);
    }

    let status = ar.status().expect("failed to invoke ar");

    assert!(status.success(), "failed to create libbmtl.a");
    println!("cargo:rustc-env=BMTL_STDLIB_DIR={}", stdlib_dir.display());
    println!("cargo:rustc-env=BMTL_STDLIB_LIB={}", stdlib_lib.display());
}
