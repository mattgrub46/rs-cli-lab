// rs-cli-lab (mattgrub46): Small helper utilities collected over time.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
