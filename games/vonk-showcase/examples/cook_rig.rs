fn main() -> Result<(), Box<dyn std::error::Error>> {
    let rig = vonk_core::render::import_skin(include_bytes!(
        "../../../crates/vonk-render/examples/robot.gltf"
    ))?;
    std::fs::write(
        concat!(env!("CARGO_MANIFEST_DIR"), "/mechanic.vskn"),
        rig.cook()?,
    )?;
    Ok(())
}
