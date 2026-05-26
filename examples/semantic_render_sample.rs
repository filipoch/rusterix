#[cfg(not(feature = "meta"))]
fn main() {
    eprintln!("This example requires `--features meta`.");
    std::process::exit(1);
}

#[cfg(feature = "meta")]
use std::io;

#[cfg(feature = "meta")]
use rusterix::meta::{MetaRegistry, SemanticRecordPrinter};
#[cfg(feature = "meta")]
use rusterix::typed::cat048;

#[cfg(feature = "meta")]
mod common;

#[cfg(feature = "meta")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = common::cat048_sample_block()?;
    let codec = cat048::codec();

    let meta = MetaRegistry::default_generated()?;
    let binding_ref = meta
        .resolve_binding(codec.binding())
        .map_err(io::Error::other)?;
    let printer = SemanticRecordPrinter::for_binding(&meta, binding_ref)?;

    let semantic_block = printer.decode_block(codec.untyped().decoder(), &bytes, Some(1))?;
    if semantic_block.printed_records() == 0 {
        return Err(io::Error::other("semantic printer rendered zero records").into());
    }

    println!(
        "semantic sample: generated CAT048 block ({} bytes)",
        bytes.len()
    );
    println!("{}", semantic_block.render_text()?);

    Ok(())
}
