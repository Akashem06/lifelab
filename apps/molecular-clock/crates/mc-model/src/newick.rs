use crate::{ModelError, NodeId, Tree};

/// Parses `(a:0.1,(b:0.2,c:0.3)x:0.4);`. Internal labels and quoted labels are kept,
/// a missing branch length reads as 0, and the root's own length is ignored.
pub fn parse(text: &str) -> Result<Tree, ModelError> {
    let mut p = Parser {
        bytes: text.as_bytes(),
        pos: 0,
        tree: Tree::default(),
    };
    p.subtree()?;
    p.skip_ws();
    p.expect(b';')?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return Err(p.fail("trailing text after ';'"));
    }
    Ok(p.tree)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    tree: Tree,
}

impl Parser<'_> {
    fn subtree(&mut self) -> Result<(NodeId, f64), ModelError> {
        self.skip_ws();
        let children = if self.peek() == Some(b'(') {
            self.pos += 1;
            let mut children = vec![self.subtree()?];
            while self.eat(b',') {
                children.push(self.subtree()?);
            }
            self.expect(b')')?;
            Some(children)
        } else {
            None
        };
        let label = self.label()?;
        let length = self.length()?;
        let id = match children {
            Some(children) => {
                let id = self.tree.join(&children)?;
                self.tree.set_label(id, label);
                id
            }
            None => {
                let label = label.ok_or_else(|| self.fail("leaf without a name"))?;
                self.tree.add_leaf(label)
            }
        };
        Ok((id, length))
    }

    fn label(&mut self) -> Result<Option<String>, ModelError> {
        self.skip_ws();
        if self.eat(b'\'') {
            let start = self.pos;
            while self.peek().is_some_and(|b| b != b'\'') {
                self.pos += 1;
            }
            let label = self.text(start);
            self.expect(b'\'')?;
            return Ok(Some(label));
        }
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|b| !b"(),:;".contains(&b) && !b.is_ascii_whitespace())
        {
            self.pos += 1;
        }
        Ok((self.pos > start).then(|| self.text(start)))
    }

    fn length(&mut self) -> Result<f64, ModelError> {
        self.skip_ws();
        if !self.eat(b':') {
            return Ok(0.0);
        }
        self.skip_ws();
        let start = self.pos;
        while self
            .peek()
            .is_some_and(|b| b.is_ascii_digit() || b"+-.eE".contains(&b))
        {
            self.pos += 1;
        }
        self.text(start)
            .parse()
            .map_err(|_| self.fail("branch length is not a number"))
    }

    fn text(&self, start: usize) -> String {
        String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned()
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn eat(&mut self, b: u8) -> bool {
        self.skip_ws();
        let hit = self.peek() == Some(b);
        self.pos += usize::from(hit);
        hit
    }

    fn expect(&mut self, b: u8) -> Result<(), ModelError> {
        if self.eat(b) {
            Ok(())
        } else {
            Err(self.fail(match b {
                b')' => "expected ')'",
                b';' => "expected ';'",
                _ => "expected closing quote",
            }))
        }
    }

    fn skip_ws(&mut self) {
        while self.peek().is_some_and(|b| b.is_ascii_whitespace()) {
            self.pos += 1;
        }
    }

    fn fail(&self, reason: &'static str) -> ModelError {
        ModelError::InvalidNewick {
            position: self.pos,
            reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_writer_output() {
        let text = "((human:0.1,chimp:0.2):0.3,mouse:0.5);";
        assert_eq!(parse(text).unwrap().to_newick().unwrap(), text);
    }

    #[test]
    fn keeps_internal_and_quoted_labels() {
        let tree = parse("('Homo sapiens':1,(b,c)bc:2.5e-1)root;").unwrap();
        let labels: Vec<_> = tree
            .ids()
            .filter_map(|id| tree.node(id).label.clone())
            .collect();
        assert_eq!(labels, ["Homo sapiens", "b", "c", "bc", "root"]);
        assert_eq!(
            tree.to_newick().unwrap(),
            "(Homo sapiens:1,(b:0,c:0)bc:0.25)root;"
        );
    }

    #[test]
    fn reports_errors_with_position() {
        assert_eq!(
            parse("(a,b"),
            Err(ModelError::InvalidNewick {
                position: 4,
                reason: "expected ')'"
            })
        );
        assert!(parse("(a,);").is_err());
        assert!(parse("(a:x,b);").is_err());
        assert!(parse("(a,b); extra").is_err());
    }
}
