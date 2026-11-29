use crate::{Alphabet, BioError, Sequence};

pub fn parse(input: &str, alphabet: Alphabet) -> Result<Vec<Sequence>, BioError> {
    let mut records = Vec::new();
    let mut current: Option<(String, Vec<u8>)> = None;

    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('>') {
            if let Some((id, body)) = current.take() {
                records.push(Sequence::new(id, alphabet, &body)?);
            }
            let id = header.split_whitespace().next().unwrap_or_default();
            current = Some((id.to_owned(), Vec::new()));
        } else {
            let (_, body) = current
                .as_mut()
                .ok_or(BioError::MissingHeader { line: index + 1 })?;
            body.extend_from_slice(line.as_bytes());
        }
    }
    if let Some((id, body)) = current {
        records.push(Sequence::new(id, alphabet, &body)?);
    }
    Ok(records)
}

pub fn write(sequences: &[Sequence], width: usize) -> String {
    let mut out = String::new();
    for seq in sequences {
        out.push('>');
        out.push_str(seq.id());
        out.push('\n');
        for chunk in seq.residues().chunks(width.max(1)) {
            out.push_str(&String::from_utf8_lossy(chunk));
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiline_records() {
        let input = ">human RHO\nMVHLT\nPEEK\n>mouse\nMVHLT\n";
        let seqs = parse(input, Alphabet::Protein).unwrap();
        assert_eq!(seqs.len(), 2);
        assert_eq!(seqs[0].id(), "human");
        assert_eq!(seqs[0].residues(), b"MVHLTPEEK");
    }

    #[test]
    fn rejects_body_before_header() {
        let err = parse("ACGT\n", Alphabet::Dna).unwrap_err();
        assert_eq!(err, BioError::MissingHeader { line: 1 });
    }

    #[test]
    fn round_trips() {
        let seqs = parse(">a\nACGTACGT\n", Alphabet::Dna).unwrap();
        assert_eq!(parse(&write(&seqs, 3), Alphabet::Dna).unwrap(), seqs);
    }
}
