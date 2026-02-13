fn main() {
    #[cfg(not(target_os = "linux"))]
    compile_error!("This build script only works on Linux");
}
