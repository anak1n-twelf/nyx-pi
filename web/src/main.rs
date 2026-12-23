//! Native host for headless rendering (`--snap`, `--tree`, `--scene`) and desktop previews.
//! `--fixture` signs in and fills the state with the native fixture data (`src/fixtures.rs`).

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.iter().any(|a| a == "--fixture") {
            nyx_web::FIXTURE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        nyx_web::start();
    }
}
