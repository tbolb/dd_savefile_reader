use anyhow::{Context, Result};
use savefile_dumper::SaveFile;

fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .context("usage: savefile_dumper <path/to/DunDefHeroes.dun>")?;
    let savefile_bytes =
        std::fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;

    let save = SaveFile::from_bytes(&savefile_bytes)?;

    println!("{:#?}", save.info());

    Ok(())
}
