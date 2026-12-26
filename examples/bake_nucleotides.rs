fn main() -> Result<(), String> {
    let data = living_in_a_cell::nucleotide_scene::bake_templates()?;
    std::fs::write("web/structures/nucleotide_fields.bin", data).map_err(|error| error.to_string())
}
