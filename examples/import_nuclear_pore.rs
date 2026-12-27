//! Convert the unmodified PDB 7R5J mmCIF to a single sector in source serial order.
//! Input layout is specific to this deposition, not a general mmCIF reader.
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufRead, BufReader, BufWriter, Write},
};

fn main() -> std::io::Result<()> {
    let input = BufReader::new(File::open("target/7R5J.cif")?);
    let mut sites = Vec::new();
    let mut chains = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut residues = BTreeMap::new();
    for line in input.lines() {
        let line = line?;
        if !line.starts_with("ATOM ") {
            continue;
        }
        let fields: Vec<_> = line.split_ascii_whitespace().collect();
        assert_eq!(fields.len(), 21);
        assert_eq!(fields[1].parse::<usize>().unwrap(), sites.len() / 16 + 1);
        assert_eq!(fields[4], ".");
        assert_eq!(fields[9], "?");
        assert_eq!(fields[20], "1");
        let chain = format!("{} {} {}", fields[6], fields[18], fields[7]);
        let next = chains.len() as u32;
        let chain = *chains.entry(chain).or_insert(next);
        let next = names.len() as u32;
        let name = *names.entry(fields[3].to_owned()).or_insert(next);
        let next = residues.len() as u32;
        let residue = *residues.entry(fields[5].to_owned()).or_insert(next);
        let sequence = fields[16].parse::<u32>().unwrap();
        assert!(chain < 128 && sequence < 4096 && name < 256 && residue < 32);
        assert_eq!(&fields[3][..1], fields[2]);
        for coordinate in &fields[10..13] {
            let nm = ((coordinate.parse::<f64>().unwrap() - 993.6) * 0.1) as f32;
            sites.extend(nm.to_le_bytes());
        }
        sites.extend((chain | sequence << 7 | name << 19 | residue << 27).to_le_bytes());
    }
    assert_eq!(sites.len(), 617133 * 16);
    assert_eq!(chains.len(), 101);
    let mut output = BufWriter::new(File::create("web/structures/7R5J.bin")?);
    output.write_all(b"7R5J")?;
    for dictionary in [chains, names, residues] {
        let mut rows: Vec<_> = dictionary.into_iter().collect();
        rows.sort_by_key(|r| r.1);
        output.write_all(&[rows.len() as u8])?;
        for (value, _) in rows {
            output.write_all(&[value.len() as u8])?;
            output.write_all(value.as_bytes())?;
        }
    }
    output.write_all(&sites)
}
