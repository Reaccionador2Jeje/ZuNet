fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len()!=4 { anyhow::bail!("usage: check_peer IDENTITY MULTIADDR PATH"); }
    use std::io::Write;
    std::io::stdout().write_all(&zunet_mobile::fetch(std::path::Path::new(&args[1]),&args[2],&args[3])?)?;
    Ok(())
}
