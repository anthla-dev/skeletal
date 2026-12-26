#![forbid(unsafe_code)]

fn main() -> std::io::Result<()> {
    std::fs::write(contract::path(), contract::typescript())
}
