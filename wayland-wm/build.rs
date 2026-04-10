use std::env;
use std::fs;
use std::path::Path;

fn main() {
    // Re-run if build script changes
    println!("cargo:rerun-if-changed=build.rs");

    // Create output directory for generated code
    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("protocols");
    fs::create_dir_all(&dest_path).unwrap();

    // Note: wlroots-rs typically handles protocol generation internally.
    // This build script is a placeholder for custom protocol generation if needed.
    
    // Example: Generate protocols from wayland-protocols
    // Uncomment and adjust paths if you need custom protocol generation:
    /*
    let proto_files = [
        "protocols/wlr-layer-shell-unstable-v1.xml",
        "protocols/wlr-output-management-unstable-v1.xml",
    ];

    for proto in &proto_files {
        wayland_scanner::generate_code(
            proto,
            &dest_path.join(format!("{}.rs", proto.replace("/", "_").replace(".xml", ""))),
            wayland_scanner::Side::Server,
        );
    }
    */

    println!("cargo:rustc-link-lib=wayland-server");
    println!("cargo:rustc-link-lib=wlroots");
}
