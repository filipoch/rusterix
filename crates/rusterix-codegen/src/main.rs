fn main() {
    if let Err(error) = rusterix_codegen::run(std::env::args().skip(1)) {
        eprintln!("rusterix-codegen: {error}");
        std::process::exit(2);
    }
}
