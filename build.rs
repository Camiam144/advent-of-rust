fn main() {
    if let Ok(libscip_dir) = std::env::var("DEP_SCIP_LIBDIR") {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", libscip_dir);
    }
}
