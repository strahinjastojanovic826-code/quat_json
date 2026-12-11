use crate::ast::QuatTokenType;

pub struct QuatQueryEngine<'a> {
    tokens: &'a [QuatTokenType],
}

impl<'a> QuatQueryEngine<'a> {
    /// Initialize the query engine with decoded quaternary tokens
    pub fn new(tokens: &'a [QuatTokenType]) -> Self {
        Self { tokens }
    }

    /// Count occurrences of a specific quaternary token type (e.g., ObjectStart, ValueNode)
    pub fn count_token_type(&self, target: QuatTokenType) -> usize {
        self.tokens.iter().filter (|&t| *t == target).count()
    }

    /// Counts how many container start tokens (`ObjectStart` or `ArrayStart`) exist in the slice.
    pub fn container_count(&self) -> usize {
        self.tokens
            .iter()
            .filter(|t| matches!(t, QuatTokenType::ObjectStart | QuatTokenType::ArrayStart))
            .count()
    }

    /// Finds indices of all `QuatTokenType::ValueNode` tokens in sequential order.
    pub fn find_keys(&self) -> Vec<usize> {
        let mut indices = Vec::new();
        for (i, token) in self.tokens.iter().enumerate() {
            if *token == QuatTokenType::ValueNode {
                indices.push(i);
            }
        }
        indices
    }

    /// Returns a zero-copy subslice starting at `start_idx` clamped to `tokens.len()`.
    pub fn slice_from(&self, start_idx: usize) -> &'a [QuatTokenType] {
        if start_idx >= self.tokens.len() {
            &[]
        } else {
            &self.tokens[start_idx..]
        }
    }

    /// Advances past a container starting at `start_idx` and returns the next token index.
    ///
    /// If `start_idx` points to `ObjectStart` or `ArrayStart`, scans forward while tracking
    /// nesting depth until the matching closing/separator boundary brings depth back to `0`.
    /// Returns `self.tokens.len()` if out of bounds or if the container is unclosed.
    pub fn skip_container(&self, start_idx: usize) -> usize {
        if start_idx >= self.tokens.len() {
            return self.tokens.len();
        }

        match self.tokens[start_idx] {
            QuatTokenType::ObjectStart | QuatTokenType::ArrayStart => {}
            _ => return start_idx + 1,
        }

        let mut depth: usize = 1;
        let mut i: usize = start_idx + 1;

        while i < self.tokens.len() {
            match self.tokens[i] {
                QuatTokenType::ObjectStart | QuatTokenType::ArrayStart => {
                    depth += 1;
                }
                QuatTokenType::Separator => {
                    if depth > 0 {
                   depth -= 1;
                   if depth == 0 {
                     return i + 1;
                    }
                }
            }
                QuatTokenType::ValueNode => {
                    // Leaf values do not alter container nesting depth.
                }
            }
            i += 1;
        }

        self.tokens.len()
    }
    
}