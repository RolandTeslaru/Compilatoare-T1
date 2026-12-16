use std::collections::HashMap;

#[derive(Default)]
pub struct StringTable {
    values: Vec<String>,
    positions: HashMap<String, usize>
}

impl StringTable {
    pub fn intern(&mut self, s: &str) -> usize {
        if let Some(&pos) = self.positions.get(s) {
            return pos;
        }
        
        let pos = self.values.len();
        self.values.push(s.to_string());
        self.positions.insert(s.to_string(), pos);
        pos
    }

    pub fn get(&self, pos: usize) -> &str {
        &self.values[pos]
    }
 }