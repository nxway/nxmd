/// All-absent documents own no payload slots. The first widget materializes
/// the original exact-capacity dense channel, including prior absent slots.
#[derive(Default)]
struct WidgetRows {
    len: usize,
    expected: usize,
    dense: Vec<Option<Block>>,
}

impl WidgetRows {
    fn empty(len: usize) -> Self {
        Self { len, expected: len, dense: Vec::new() }
    }

    fn push(&mut self, value: Option<Block>) {
        if self.dense.is_empty() && value.is_some() {
            self.dense.reserve_exact(self.expected);
            self.dense.resize_with(self.len, || None);
        }
        if self.dense.capacity() > 0 {
            self.dense.push(value);
        }
        self.len += 1;
    }

    fn get(&self, row: usize) -> Option<&Option<Block>> {
        if row >= self.len { return None }
        Some(self.dense.get(row).unwrap_or(&None))
    }

    fn iter(&self) -> impl ExactSizeIterator<Item = &Option<Block>> {
        (0..self.len).map(|row| &self[row])
    }

    fn occupied(&self) -> impl Iterator<Item = (usize, &Block)> {
        self.dense.iter().enumerate().filter_map(|(i, v)| Some((i, v.as_ref()?)))
    }
}

impl std::ops::Index<usize> for WidgetRows {
    type Output = Option<Block>;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("widget row index out of bounds")
    }
}

