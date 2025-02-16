use qnote::server::*;

fn main() {
    println!("Starting qnote server");
    server_builder::build().serve();
}
