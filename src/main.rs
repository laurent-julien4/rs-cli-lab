// rs-cli-lab (laurent-julien4): Personal setup and utility scripts.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
