use std::io::{self, Read};
fn main() {
    let mut input = Vec::new();
    let result = io::stdin()
        .take(65_537)
        .read_to_end(&mut input)
        .map_err(|_| "stdin read error".to_owned())
        .and_then(|_| memphis_agora_worker::run_json(&input));
    match result {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}
