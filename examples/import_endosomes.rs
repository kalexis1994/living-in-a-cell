//! Read a narrow cellPACK 2.1 subset without loading external assets or grids.
use serde_json::Value;
use std::collections::HashSet;
type Result<T> = std::result::Result<T, String>;

fn require(ok: bool, path: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(format!("{path}: unsupported or missing value"))
    }
}
fn number(value: &Value, path: &str) -> Result<f64> {
    value
        .as_f64()
        .filter(|x| x.is_finite() && *x > 0.)
        .ok_or_else(|| format!("{path}: expected positive number"))
}
fn fields(value: &Value, allowed: &[&str], path: &str) -> Result<()> {
    for key in value.as_object().ok_or_else(|| path.to_owned())?.keys() {
        require(allowed.contains(&key.as_str()), &format!("{path}.{key}"))?;
    }
    Ok(())
}
fn object(objects: &Value, key: &str, parents: &mut HashSet<String>) -> Result<Value> {
    let path = format!("objects.{key}");
    require(
        parents.insert(key.to_string()),
        &format!("{path}.inherit (cycle)"),
    )?;
    let source = &objects[key];
    fields(
        source,
        &[
            "inherit",
            "type",
            "representations",
            "radius",
            "packing_mode",
            "gradient",
            "color",
            "jitter_attempts",
        ],
        &path,
    )?;
    let mut resolved = if let Some(parent) = source.get("inherit") {
        object(
            objects,
            parent.as_str().ok_or_else(|| format!("{path}.inherit"))?,
            parents,
        )?
    } else {
        serde_json::json!({})
    };
    for (field, value) in source.as_object().unwrap() {
        resolved[field] = value.clone();
    }
    Ok(resolved)
}
fn visit(
    root: &Value,
    entry: &Value,
    path: &str,
    depth: usize,
    seen: &mut HashSet<String>,
    nodes: &mut Vec<(String, Value, u64)>,
) -> Result<()> {
    let (node, path) = if let Some(key) = entry.as_str() {
        require(
            seen.insert(key.into()),
            &format!("{path} (cycle or duplicate)"),
        )?;
        (&root["composition"][key], format!("composition.{key}"))
    } else {
        (entry, path.to_owned())
    };
    fields(node, &["object", "count", "regions"], &path)?;
    if depth == 0 {
        require(
            node.get("object").is_none() && node.get("count").is_none(),
            &path,
        )?;
    }
    if depth > 0 {
        let key = node["object"]
            .as_str()
            .ok_or_else(|| format!("{path}.object"))?;
        let model = object(&root["objects"], key, &mut HashSet::new())?;
        let count = node["count"]
            .as_u64()
            .filter(|n| *n > 0 && *n <= 2048)
            .ok_or_else(|| format!("{path}.count"))?;
        let mesh = model["type"] == "mesh";
        require(
            (mesh && (1..=2).contains(&depth)) || (depth == 2 && model["type"] == "single_sphere"),
            &format!("objects.{key}.type"),
        )?;
        require(!mesh || count == 1, &format!("{path}.count"))?;
        nodes.push((key.into(), model, count));
    }
    if let Some(regions) = node.get("regions") {
        fields(regions, &["interior"], &format!("{path}.regions"))?;
        let children = regions["interior"]
            .as_array()
            .ok_or_else(|| format!("{path}.regions.interior"))?;
        let expected = match depth {
            0 => 1,
            1 => 2,
            _ => 0,
        };
        require(
            children.len() == expected,
            &format!("{path}.regions.interior"),
        )?;
        for (i, child) in children.iter().enumerate() {
            visit(
                root,
                child,
                &format!("{path}.regions.interior[{i}]"),
                depth + 1,
                seen,
                nodes,
            )?;
        }
    }
    Ok(())
}
fn compile(root: &Value) -> Result<String> {
    require(root["format_version"] == "2.1", "format_version")?;
    fields(
        root,
        &[
            "version",
            "format_version",
            "name",
            "description",
            "randomness_seed",
            "bounding_box",
            "units",
            "grid_file_path",
            "objects",
            "composition",
            "gradients",
        ],
        "recipe",
    )?;
    let mut nodes = Vec::new();
    let mut seen = HashSet::new();
    visit(
        root,
        &Value::from("bounding_area"),
        "composition",
        0,
        &mut seen,
        &mut nodes,
    )?;
    require(
        nodes.len() == 3 && seen.len() == root["composition"].as_object().unwrap().len(),
        "composition",
    )?;
    let (name, sphere, count) = nodes
        .iter()
        .find(|n| n.1["type"] == "single_sphere")
        .ok_or("composition.endosome")?;
    let seed = root["randomness_seed"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("randomness_seed")?;
    eprintln!("Requested {count} spheres, seed {seed}");
    if root.get("grid_file_path").is_some() {
        eprintln!("grid_file_path: external grid ignored");
    }
    require(
        sphere["packing_mode"] == "gradient",
        &format!("objects.{name}.packing_mode"),
    )?;
    let gradient = sphere["gradient"]
        .as_str()
        .ok_or_else(|| format!("objects.{name}.gradient"))?;
    let g = &root["gradients"][gradient];
    let prefix = format!("gradients.{gradient}");
    fields(
        g,
        &[
            "name",
            "description",
            "mode",
            "mode_settings",
            "weight_mode",
            "weight_mode_settings",
            "pick_mode",
            "reversed",
            "invert",
        ],
        &prefix,
    )?;
    fields(
        &g["mode_settings"],
        &["object", "scale_to_next_surface"],
        &format!("{prefix}.mode_settings"),
    )?;
    fields(
        &g["weight_mode_settings"],
        &["decay_length"],
        &format!("{prefix}.weight_mode_settings"),
    )?;
    for (key, expected) in [
        ("mode", "surface"),
        ("pick_mode", "linear"),
        ("weight_mode", "exponential"),
    ] {
        require(g[key] == expected, &format!("{prefix}.{key}"))?;
    }
    for key in ["invert", "reversed"] {
        require(
            g[key].is_null() || g[key] == false,
            &format!("{prefix}.{key}"),
        )?;
    }
    require(
        g["mode_settings"]["scale_to_next_surface"] == false,
        &format!("{prefix}.mode_settings.scale_to_next_surface"),
    )?;
    let target = g["mode_settings"]["object"]
        .as_str()
        .ok_or_else(|| format!("{prefix}.mode_settings.object"))?;
    let decay = number(
        &g["weight_mode_settings"]["decay_length"],
        &format!("{prefix}.weight_mode_settings.decay_length"),
    )?;
    let radius = number(&sphere["radius"], &format!("objects.{name}.radius"))?;
    let mut shells = nodes.iter().filter(|n| n.1["type"] == "mesh");
    let outer = shells.next().ok_or("composition.membrane")?;
    let inner = shells.next().ok_or("composition.nucleus")?;
    require(
        seen.contains(target) && root["composition"][target]["object"] == inner.0,
        &format!("{prefix}.mode_settings.object"),
    )?;
    let mut errors = Vec::new();
    if root["units"] != "nm" {
        errors.push("units: expected calibrated nm".to_string());
    }
    for (key, model, _) in [outer, inner] {
        let mesh = &model["representations"]["mesh"];
        let path = format!("objects.{key}.representations.mesh");
        if mesh["format"] != "builtin_sphere" || mesh.get("path").is_some() {
            errors.push(format!("{path}: unverified mesh registration"));
        } else {
            require(
                mesh["center"] == serde_json::json!([0, 0, 0]),
                &format!("{path}.center"),
            )?;
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    let shell_radius = |key: &str, model: &Value| {
        number(
            &model["representations"]["mesh"]["radius"],
            &format!("objects.{key}.representations.mesh.radius"),
        )
    };
    let cell = shell_radius(&outer.0, &outer.1)?;
    let nucleus = shell_radius(&inner.0, &inner.1)?;
    require(
        radius >= 64. && cell > nucleus + 2. * radius + 200. && cell <= 30000.,
        "objects (shell clearance)",
    )?;
    for i in 0..3 {
        for (j, bound) in [-cell, cell].into_iter().enumerate() {
            require(
                root["bounding_box"][j][i].as_f64() == Some(bound),
                &format!("bounding_box[{j}][{i}]"),
            )?;
        }
    }
    Ok(format!(
        "// Generated by import_endosomes from the synthetic fixture. Lengths in nm.\npub const COUNT: usize = {count};\npub const SEED: u32 = {seed};\npub const CELL: f64 = {cell:?};\npub const NUCLEUS: f64 = {nucleus:?};\npub const RADIUS: f64 = {radius:?};\npub const DECAY: f64 = {decay:?};"
    ))
}

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .ok_or("Expected a recipe filename")?;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let recipe = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    println!("{}", compile(&recipe)?);
    Ok(())
}
#[test]
fn validate_fixture_and_reject_unsupported_inputs() {
    let input: Value =
        serde_json::from_str(include_str!("../recipes/synthetic_endosomes.json")).unwrap();
    assert_eq!(
        compile(&input).unwrap(),
        include_str!("../src/endosomes/recipe.rs")
            .replace("\r\n", "\n")
            .trim()
    );
    for (pointer, value, field) in [
        (
            "/objects/endosome/inherit",
            Value::from("endosome"),
            "inherit",
        ),
        (
            "/objects/endosome/packing_mode",
            Value::from("random"),
            "packing_mode",
        ),
        (
            "/composition/membrane/regions/interior/0",
            Value::from("unknown"),
            "unknown",
        ),
        ("/units", Value::from("px"), "units"),
        (
            "/objects/cell_shell/representations/mesh/format",
            Value::from("obj"),
            "mesh",
        ),
        (
            "/composition/membrane/regions/interior/1/count",
            Value::from(-1),
            "count",
        ),
    ] {
        let mut altered = input.clone();
        *altered.pointer_mut(pointer).unwrap() = value;
        assert!(compile(&altered).unwrap_err().contains(field));
    }
}
