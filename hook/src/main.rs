//! The hook as the command a host runs: `my-hook manifest` prints what it
//! is, `my-hook handle` reads one request on stdin and prints its events.

fn main() {
    std::process::exit(mesher_hook_sdk::run(&my_hook::manifest(), my_hook::handle));
}
